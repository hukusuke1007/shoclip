//! 撮った後の、時間のかかる処理。画面を止めないよう、別のスレッドで動かす。

use std::fs;
use std::path::{Path, PathBuf};

use shoclip_core::geometry::gif_size;
use shoclip_core::settings::Format;
use shoclip_mac::capture::Shot;
use shoclip_mac::thumbnail::Thumbnail;
use shoclip_mac::{gif, sheet};
use shoclip_service::Service;

/// 1回の録画。
#[derive(Clone)]
pub struct Job {
    pub shot: Shot,
    pub format: Format,
    pub stem: String,
}

pub struct Stored {
    pub thumbnail: Option<Thumbnail>,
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
    let result = service.place(&file, &job.stem).map_or_else(
        |error| {
            eprintln!("保存できませんでした: {}", error.0);
            Err(Unsaved {
                file,
                stem: job.stem,
            })
        },
        |file| Ok(Saved { file, fell_back }),
    );
    Stored { thumbnail, result }
}

/// エージェントに渡すコマの画像を作る。
pub fn frames(service: &Service, clip: &Path) -> Vec<PathBuf> {
    let name = clip.file_stem().unwrap_or_default().to_string_lossy();
    sheet::draw(clip, service.files().frames(), &name).unwrap_or_else(|error| {
        eprintln!("コマの画像を作れませんでした: {error}");
        Vec::new()
    })
}
