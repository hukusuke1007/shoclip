//! 動画の1コマと、知らせに出す縮小画像。

use std::path::Path;

use objc2::AnyThread;
use objc2::rc::Retained;
use objc2_app_kit::NSBitmapImageRep;
use objc2_av_foundation::{AVAssetImageGenerator, AVURLAsset};
use objc2_core_foundation::{
    CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType, CGPoint, CGRect, CGSize,
};
use objc2_core_graphics::CGImage;
use objc2_core_media::CMTime;
use objc2_foundation::{NSString, NSURL};
use objc2_image_io::{
    CGImageSource, kCGImageSourceCreateThumbnailFromImageAlways,
    kCGImageSourceThumbnailMaxPixelSize,
};

use shoclip_core::limits::PREVIEW_SIDE;

use crate::canvas::{empty, paint};
use crate::clipboard::url;
use crate::still::save;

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

/// 動画の長さ（秒）。
fn length(video: &Path) -> Option<f64> {
    let url = url(video)?;
    // SAFETY: 引数はどれも有効なオブジェクト。
    let seconds = unsafe {
        AVURLAsset::URLAssetWithURL_options(&url, None)
            .duration()
            .seconds()
    };
    seconds.is_finite().then_some(seconds)
}

/// 縮小画像の長いほうの辺。2倍の画面で、知らせの幅に足りる。
const SIDE: f64 = 432.0;

/// 長いほうの辺を `side` までに縮めて読む。元が小さければ、そのまま。
fn small(file: &Path, side: f64) -> Option<CFRetained<CGImage>> {
    let side = CFNumber::new_f64(side);
    // SAFETY: キーは ImageIO が持つ定数で、値はその求める型に合わせてある。
    unsafe {
        let source = CGImageSource::with_url((*url(file)?).as_ref(), None)?;
        let options = CFDictionary::<CFString, CFType>::from_slices(
            &[
                kCGImageSourceCreateThumbnailFromImageAlways,
                kCGImageSourceThumbnailMaxPixelSize,
            ],
            &[CFBoolean::new(true).as_ref(), side.as_ref()],
        );
        source.thumbnail_at_index(0, Some(options.as_opaque()))
    }
}

/// エージェントに見せる大きさに縮めて、`to` に PNG で書く。書けたら `true` を返す。
#[must_use]
pub fn preview(file: &Path, to: &Path) -> bool {
    small(file, PREVIEW_SIDE).is_some_and(|image| save(&image, 1.0, to))
}

/// 知らせに出す、小さな1枚目。
#[derive(Clone)]
pub struct Thumbnail {
    image: Retained<CGImage>,
    /// 動画の長さ
    seconds: Option<f64>,
}

// SAFETY: `CGImage` は作った後に変わらず、どのスレッドからも読める。
unsafe impl Send for Thumbnail {}

impl Thumbnail {
    /// 動画、GIF、画像の、どれからでも作る。
    #[must_use]
    pub fn of(file: &Path) -> Option<Self> {
        let is_video = file.extension().is_some_and(|kind| kind == "mp4");
        if is_video {
            let image = frame_at(file, 0.0, Some(SIDE))?;
            let seconds = length(file);
            Some(Self { image, seconds })
        } else {
            small(file, SIDE).map(|image| Self::still(image.into()))
        }
    }

    /// 小さく描き直す。元の画像を持ち続けると、画面全体で 20 MB を超える。
    pub(crate) fn shrink(image: &CGImage) -> Option<Self> {
        let bitmap = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), image);
        #[allow(clippy::cast_precision_loss)]
        let (width, height) = (bitmap.pixelsWide() as f64, bitmap.pixelsHigh() as f64);
        let scale = (SIDE / width.max(height)).min(1.0);
        let side = |length: f64| (length * scale).round().max(1.0);
        let (width, height) = (side(width), side(height));
        let canvas = empty(width, height)?;
        let all = CGRect::new(CGPoint::ZERO, CGSize::new(width, height));
        paint(&canvas, || {
            bitmap.drawInRect(all);
        })?;
        canvas.CGImage().map(Self::still)
    }

    const fn still(image: Retained<CGImage>) -> Self {
        Self {
            image,
            seconds: None,
        }
    }

    #[must_use]
    pub fn image(&self) -> &CGImage {
        &self.image
    }

    #[must_use]
    pub const fn seconds(&self) -> Option<f64> {
        self.seconds
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gif::{Encoder, Frame};

    #[test]
    fn a_picture_file_becomes_a_small_thumbnail() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("clip.gif");
        let mut encoder =
            Encoder::new(std::fs::File::create(&file).unwrap(), 600, 300, &[]).unwrap();
        encoder
            .write_frame(&Frame::from_rgb(600, 300, &[200, 0, 0].repeat(600 * 300)))
            .unwrap();
        drop(encoder);

        let thumbnail = Thumbnail::of(&file).unwrap();
        let image = Some(thumbnail.image());
        assert_eq!((CGImage::width(image), CGImage::height(image)), (432, 216));
        assert!(Thumbnail::of(&root.path().join("ない.png")).is_none());
    }
}
