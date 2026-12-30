//! 撮った後の、時間のかかる処理。画面を止めないよう、別のスレッドで動かす。

use std::fs;
use std::path::{Path, PathBuf};

use shoclip_core::geometry::{Frame, gif_size};
use shoclip_core::session::Kind;
use shoclip_core::settings::{Folder, Format, ImageFormat};
use shoclip_core::trouble::Trouble;
use shoclip_mac::capture::Shot;
use shoclip_mac::clipboard::{self, Picture};
use shoclip_mac::thumbnail::Thumbnail;
use shoclip_mac::{gif, sheet, still};
use shoclip_service::Service;
use shoclip_service::texts::fill;

use crate::system;

/// 1回の録画。
#[derive(Clone)]
pub struct Job {
    pub shot: Shot,
    pub format: Format,
    pub stem: String,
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

    pub fn open(file: PathBuf) -> Self {
        let thumbnail = Thumbnail::of(&file);
        Self::new(file, thumbnail)
    }

    /// クリップボードに入れる。
    pub fn copy(&self) -> bool {
        match &self.picture {
            Some(picture) => system::copy_image(&self.file, picture),
            None => system::copy(&[&self.file]),
        }
    }
}

pub struct Stored {
    /// 保存先の名前
    pub folder: String,
    pub result: Result<Saved, Unsaved>,
}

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
    let video = job.shot.file;
    let thumbnail = Thumbnail::of(&video);
    let mut file = video.clone();
    let mut fell_back = false;
    if job.format == Format::Gif {
        let made = service.files().recording(id, Format::Gif.extension());
        match gif::convert(&video, gif_size(job.shot.frame.source), &made, progress) {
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
    fs::rename(&job.shot.file, &to).map_err(|_| Trouble::NotWritten)?;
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
    let folder = settings.folder(kind);
    let result = match service.place(&unsaved.file, folder, &unsaved.stem) {
        Ok(file) => Ok(Saved {
            clip: Clip::new(file, unsaved.thumbnail),
            fell_back,
        }),
        Err(error) => {
            eprintln!("保存できませんでした: {}", error.0);
            Err(unsaved)
        }
    };
    Stored {
        folder: service.texts().folder(folder),
        result,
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
    pub folder: String,
    /// 移し終えたか、もうなくなっていた、元のファイル
    pub done: Vec<PathBuf>,
    /// 最後に移したもの
    pub last: Option<Clip>,
    /// 移せなかったものの縮小画像
    pub failed: Option<Option<Thumbnail>>,
}

pub fn move_all(service: &Service, unsaved: &[Unsaved], folder: &Path) -> Moved {
    let mut moved = Moved {
        folder: service.texts().folder(&Folder::Other(folder.into())),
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
                moved.failed = Some(one.thumbnail.clone());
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
