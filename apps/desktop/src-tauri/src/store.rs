//! 撮った後の、時間のかかる処理。画面を止めないよう、別のスレッドで動かす。

use std::fs;
use std::path::{Path, PathBuf};

use shoclip_core::geometry::{Frame, Rect, gif_size};
use shoclip_core::session::Kind;
use shoclip_core::settings::{Format, ImageFormat};
use shoclip_core::trouble::Trouble;
use shoclip_mac::capture::{Shot, Take};
use shoclip_mac::clipboard::{self, Picture};
use shoclip_mac::thumbnail::Thumbnail;
use shoclip_mac::{gif, join, sheet, still};
use shoclip_service::Service;
use shoclip_service::texts::fill;

use crate::system;

/// 1回の録画。
#[derive(Clone)]
pub struct Job {
    pub shot: Shot,
    pub format: Format,
    pub stem: String,
    /// 撮り終えたら入る
    pub take: Take,
}

impl Job {
    /// 途中で範囲の大きさを変えたので、いくつかのファイルに分かれているか。
    pub fn is_cut(&self) -> bool {
        self.take.parts.len() > 1
    }

    /// 保存せずに捨てる。
    pub fn discard(&self) {
        let _ = fs::remove_file(&self.shot.file);
        for part in &self.take.parts {
            let _ = fs::remove_file(&part.file);
        }
    }

    /// 1つの動画にまとめて、その範囲と一緒に返す。まとめられなければ、分かれたまま残す。
    fn whole(&self, progress: impl Fn(f64)) -> Result<(PathBuf, Rect), Trouble> {
        let Shot {
            file, scale, rate, ..
        } = &self.shot;
        if !self.is_cut() {
            let part = self.take.parts.first();
            let region = part.map_or(self.shot.frame.source, |part| part.place);
            return Ok((file.clone(), region));
        }
        let whole = file.with_extension("whole.mp4");
        let region = join::join(&self.take, (*scale, *rate), &whole, progress)
            .inspect_err(|_| drop(fs::remove_file(&whole)))?;
        for part in &self.take.parts {
            let _ = fs::remove_file(&part.file);
        }
        Ok((whole, region))
    }
}

/// 保存したものと、その見た目。取り違えないように、組にして渡す。
pub struct Clip {
    pub file: PathBuf,
    pub thumbnail: Option<Thumbnail>,
    /// 画像なら、その中身
    picture: Option<Picture>,
}

impl Clip {
    /// ファイルを読むので、画面のスレッドから呼ばない。
    pub fn new(file: PathBuf, thumbnail: Option<Thumbnail>) -> Self {
        let picture = clipboard::read(&file);
        Self {
            file,
            thumbnail,
            picture,
        }
    }

    /// クリップボードに入れる。
    pub fn copy(&self) -> bool {
        match &self.picture {
            Some(picture) => system::copy_image(&self.file, picture),
            None => system::copy(&[&self.file]),
        }
    }
}

/// 置けなかったものは、範囲の大きさを変えた録画なら、いくつかあることがある。
pub type Stored = Result<Saved, Vec<Unsaved>>;

pub struct Saved {
    pub clip: Clip,
    /// GIF にできず、MP4 のまま保存した
    pub fell_back: bool,
}

/// 保存先に置けなかった動画。キャッシュのフォルダに残っている。
#[derive(Clone)]
pub struct Unsaved {
    pub file: PathBuf,
    pub stem: String,
    pub thumbnail: Option<Thumbnail>,
}

pub fn store(service: &Service, job: Job, id: u64, progress: impl Fn(f64)) -> Stored {
    let is_gif = job.format == Format::Gif;
    // GIF にするときは、まとめるのを前の半分とみなす。
    let (first, rest) = match (job.is_cut(), is_gif) {
        (true, true) => (0.5, 0.5),
        _ => (1.0, 1.0),
    };
    let (video, region) = match job.whole(|value| progress(value * first)) {
        Ok(whole) => whole,
        Err(error) => {
            eprintln!("1つにまとめられませんでした: {error:?}");
            let parts = job.take.parts.into_iter().map(|part| Unsaved {
                thumbnail: Thumbnail::of(&part.file),
                file: part.file,
                stem: job.stem.clone(),
            });
            return Err(parts.collect());
        }
    };
    let progress = |value: f64| progress(value.mul_add(rest, 1.0 - rest));
    let thumbnail = Thumbnail::of(&video);
    let mut file = video.clone();
    let mut fell_back = false;
    if is_gif {
        let made = service.files().recording(id, Format::Gif.extension());
        match gif::convert(&video, gif_size(region), &made, progress) {
            Ok(()) => {
                let _ = fs::remove_file(&video);
                file = made;
            }
            Err(error) => {
                eprintln!("GIF にできませんでした: {error}");
                let _ = fs::remove_file(&made);
                fell_back = true;
            }
        }
    }
    let unsaved = Unsaved {
        file,
        stem: job.stem,
        thumbnail,
    };
    place(service, unsaved, fell_back)
}

/// エージェントが頼んだ動画を、専用のフォルダに置く。
pub fn keep(service: &Service, job: &Job) -> Result<PathBuf, Trouble> {
    service.files().sweep();
    let to = service.files().fresh_frame(&job.stem, "mp4");
    let (video, _) = job.whole(|_| ())?;
    fs::rename(video, &to).map_err(|_| Trouble::NotWritten)?;
    Ok(to)
}

/// 設定の保存先に移す。
fn place(service: &Service, unsaved: Unsaved, fell_back: bool) -> Stored {
    // 起動したままでも、古いものを残し続けない。
    service.files().sweep();
    let kind = if is_image(&unsaved.file) {
        Kind::Image
    } else {
        Kind::Video
    };
    let settings = service.settings();
    match service.place(&unsaved.file, settings.folder(kind), &unsaved.stem) {
        Ok(file) => Ok(Saved {
            clip: Clip::new(file, unsaved.thumbnail),
            fell_back,
        }),
        Err(error) => {
            eprintln!("保存できませんでした: {}", error.0);
            Err(vec![unsaved])
        }
    }
}

/// 画像を撮って、保存する。
///
/// 撮れなければ、その理由を返す。
pub fn shoot(
    service: &Service,
    display: u32,
    frame: Frame,
    stem: String,
    id: u64,
) -> Result<Stored, Trouble> {
    let file = service
        .files()
        .recording(id, service.settings().image_format.extension());
    let thumbnail = still::take(display, frame, &file)?;
    let unsaved = Unsaved {
        file,
        stem,
        thumbnail,
    };
    Ok(place(service, unsaved, false))
}

pub fn is_image(file: &Path) -> bool {
    ImageFormat::of(file).is_some()
}

/// 別の場所に移した結果。
pub struct Moved {
    /// 移し終えたか、もうなくなっていた、元のファイル
    pub done: Vec<PathBuf>,
    /// 最後に移したもの
    pub last: Option<Clip>,
    /// 移せなかったもの
    pub failed: Option<Unsaved>,
}

pub fn move_all(service: &Service, unsaved: &[Unsaved], folder: &Path) -> Moved {
    let mut moved = Moved {
        done: Vec::new(),
        last: None,
        failed: None,
    };
    for one in unsaved {
        // 長く動かしている間に掃除されたか、自分で取り出している。
        if matches!(one.file.try_exists(), Ok(false)) {
            moved.done.push(one.file.clone());
            continue;
        }
        match service.place_in(&one.file, folder, &one.stem) {
            Ok(file) => {
                moved.done.push(one.file.clone());
                moved.last = Some(Clip::new(file, one.thumbnail.clone()));
            }
            Err(error) => {
                eprintln!("保存できませんでした: {}", error.0);
                moved.failed = Some(one.clone());
            }
        }
    }
    moved
}

/// エージェントに渡すコマの画像を作る。
pub fn frames(service: &Service, clip: &Path) -> Vec<PathBuf> {
    let name = clip.file_stem().unwrap_or_default().to_string_lossy();
    let title = |seconds: f64| {
        let seconds = format!("{seconds:.1}");
        fill(&service.texts().frames.title, &[("seconds", &seconds)])
    };
    sheet::draw(clip, service.files().frames(), &name, title).unwrap_or_else(|error| {
        eprintln!("コマの画像を作れませんでした: {error}");
        Vec::new()
    })
}
