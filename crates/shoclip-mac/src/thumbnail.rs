//! 動画の1コマ。

use std::path::Path;

use objc2::rc::Retained;
use objc2_av_foundation::{AVAssetImageGenerator, AVURLAsset};
use objc2_core_foundation::CGSize;
use objc2_core_graphics::CGImage;
use objc2_core_media::CMTime;
use objc2_foundation::{NSString, NSURL};

/// `seconds` に出ている1枚。`side` は、長いほうの辺のピクセル数の上限。
#[must_use]
pub fn frame_at(video: &Path, seconds: f64, side: Option<f64>) -> Option<Retained<CGImage>> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(video.to_str()?));
    // SAFETY: 引数はどれも有効なオブジェクトで、`actual_time` は省略できる。
    unsafe {
        let asset = AVURLAsset::URLAssetWithURL_options(&url, None);
        let generator = AVAssetImageGenerator::assetImageGeneratorWithAsset(&asset);
        if let Some(side) = side {
            generator.setMaximumSize(CGSize::new(side, side));
        }
        let exactly = CMTime::new(0, 1);
        generator.setRequestedTimeToleranceBefore(exactly);
        generator.setRequestedTimeToleranceAfter(exactly);
        let at = CMTime::with_seconds(seconds, 60_000);
        #[allow(deprecated)]
        generator
            .copyCGImageAtTime_actualTime_error(at, std::ptr::null_mut())
            .ok()
    }
}

/// 知らせに出す、小さな1枚目。
pub struct Thumbnail(Retained<CGImage>);

// SAFETY: `CGImage` は作った後に変わらず、どのスレッドからも読める。
unsafe impl Send for Thumbnail {}

impl Thumbnail {
    #[must_use]
    pub fn of(video: &Path) -> Option<Self> {
        frame_at(video, 0.0, Some(224.0)).map(Self)
    }

    #[must_use]
    pub fn image(&self) -> &CGImage {
        &self.0
    }
}
