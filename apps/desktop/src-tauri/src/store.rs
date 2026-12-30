//! 撮った後の、時間のかかる処理。画面を止めないよう、別のスレッドで動かす。

use std::fs;
use std::path::{Path, PathBuf};

use shoclip_core::geometry::{Frame, gif_size};
use shoclip_core::settings::{Folder, Format};
use shoclip_mac::capture::Shot;
use shoclip_mac::thumbnail::Thumbnail;
use shoclip_mac::{gif, sheet, still};
use shoclip_service::{Service, name_of};

/// 1回の録画。
#[derive(Clone)]
pub struct Job {
    pub shot: Shot,
    pub format: Format,
    pub stem: String,
}

pub struct Stored {
    pub thumbnail: Option<Thumbnail>,
    /// 保存先の名前
    pub folder: String,
    pub result: Result<Saved, Unsaved>,
}

pub struct Saved {
    pub file: PathBuf,
    /// GIF にできず、MP4 のまま保存した
    pub fell_back: bool,
}

/// 保存先に置けなかった動画。キャッシュのフォルダに残っている。
#[derive(Clone)]
pub struct Unsaved {
    pub file: PathBuf,
    pub stem: String,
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
    let (folder, result) = place(service, file, job.stem, fell_back);
    Stored {
        thumbnail,
        folder,
        result,
    }
}

/// 設定の保存先に移し、保存先の名前と結果を返す。
fn place(
    service: &Service,
    file: PathBuf,
    stem: String,
    fell_back: bool,
) -> (String, Result<Saved, Unsaved>) {
    // 起動したままでも、古いものを残し続けない。
    service.files().sweep();
    let folder = service.settings().folder;
    let result = match service.place(&file, &folder, &stem) {
        Ok(file) => Ok(Saved { file, fell_back }),
        Err(error) => {
            eprintln!("保存できませんでした: {}", error.0);
            Err(Unsaved { file, stem })
        }
    };
    (name_of(&folder), result)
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
) -> Result<Stored, String> {
    let file = service.files().recording(id, "png");
    let thumbnail = still::take(display, frame, &file)?;
    let (folder, result) = place(service, file, stem, false);
    Ok(Stored {
        thumbnail,
        folder,
        result,
    })
}

pub fn is_image(file: &Path) -> bool {
    file.extension().is_some_and(|extension| extension == "png")
}

/// 別の場所に移した結果。
pub struct Moved {
    pub folder: String,
    /// 移し終えた、元のファイル
    pub done: Vec<PathBuf>,
    /// 最後に移した動画
    pub last: Option<PathBuf>,
    pub has_failed: bool,
}

pub fn move_all(service: &Service, unsaved: &[Unsaved], folder: &Path) -> Moved {
    let mut moved = Moved {
        folder: name_of(&Folder::Other(folder.into())),
        done: Vec::new(),
        last: None,
        has_failed: false,
    };
    for one in unsaved {
        match service.place_in(&one.file, folder, &one.stem) {
            Ok(file) => {
                moved.done.push(one.file.clone());
                moved.last = Some(file);
            }
            Err(error) => {
                eprintln!("保存できませんでした: {}", error.0);
                moved.has_failed = true;
            }
        }
    }
    moved
}

/// エージェントに渡すコマの画像を作る。
pub fn frames(service: &Service, clip: &Path) -> Vec<PathBuf> {
    let name = clip.file_stem().unwrap_or_default().to_string_lossy();
    sheet::draw(clip, service.files().frames(), &name).unwrap_or_else(|error| {
        eprintln!("コマの画像を作れませんでした: {error}");
        Vec::new()
    })
}
