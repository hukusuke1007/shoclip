//! 画面の範囲を、1枚の画像にする。

use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_core_foundation::{CFDictionary, CFNumber, CFString, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGImage, kCGColorSpaceSRGB};
use objc2_foundation::NSError;
use objc2_image_io::{
    CGImageDestination, kCGImageDestinationLossyCompressionQuality, kCGImagePropertyDPIHeight,
    kCGImagePropertyDPIWidth,
};
use objc2_screen_capture_kit::{
    SCContentFilter, SCScreenshotManager, SCShareableContent, SCStreamConfiguration,
};
use shoclip_core::geometry::Frame;
use shoclip_core::settings::ImageFormat;
use shoclip_core::trouble::Trouble;

use crate::capture::{Held, describe, everything_but_us};
use crate::clipboard::{kind, url};
use crate::thumbnail::Thumbnail;

/// 許可の確認などで、返事が来ないことがある。
const LIMIT: Duration = Duration::from_secs(10);

/// JPEG の画質。0 から 1。小さな文字の周りのにじみが、気にならない値にする。PNG では使われない。
const QUALITY: f64 = 0.9;

/// 撮って、`file` の拡張子の形式で書き、縮小画像を返す。返事を待つので、画面のスレッドから呼ばない。
///
/// # Errors
/// 撮れないか、書けないとき。
pub fn take(display: u32, frame: Frame, file: &Path) -> Result<Option<Thumbnail>, Trouble> {
    let screens = screens()?;
    let filter = everything_but_us(&screens, display)?;
    let image = shoot(&filter, &configuration(frame))?;
    if !write(&image, frame, file) {
        return Err(Trouble::NotWritten);
    }
    Ok(Thumbnail::shrink(&image))
}

fn screens() -> Result<Retained<SCShareableContent>, Trouble> {
    let (reply, answer) = channel();
    let found = RcBlock::new(
        move |content: *mut SCShareableContent, error: *mut NSError| {
            // SAFETY: 渡されるのは、有効なオブジェクトか null。
            let (content, error) = unsafe { (Retained::retain(content), error.as_ref()) };
            let _ = reply.send(content.map(Held).ok_or_else(|| describe(error)));
        },
    );
    // SAFETY: ブロックは、呼ばれるまで ScreenCaptureKit が持つ。
    unsafe {
        SCShareableContent::getShareableContentExcludingDesktopWindows_onScreenWindowsOnly_completionHandler(
            false, false, &found,
        );
    }
    wait(&answer)
}

fn shoot(
    filter: &SCContentFilter,
    configuration: &SCStreamConfiguration,
) -> Result<Retained<CGImage>, Trouble> {
    let (reply, answer) = channel();
    let taken = RcBlock::new(move |image: *mut CGImage, error: *mut NSError| {
        // SAFETY: 渡されるのは、有効なオブジェクトか null。
        let (image, error) = unsafe { (Retained::retain(image), error.as_ref()) };
        let _ = reply.send(image.map(Held).ok_or_else(|| describe(error)));
    });
    // SAFETY: ブロックは、呼ばれるまで ScreenCaptureKit が持つ。
    unsafe {
        SCScreenshotManager::captureImageWithFilter_configuration_completionHandler(
            filter,
            configuration,
            Some(&taken),
        );
    }
    wait(&answer)
}

fn wait<T>(answer: &Receiver<Result<Held<T>, Trouble>>) -> Result<T, Trouble> {
    let answer = answer.recv_timeout(LIMIT);
    let held = answer.map_err(|_| Trouble::NoPicture)??;
    Ok(held.0)
}

fn configuration(frame: Frame) -> Retained<SCStreamConfiguration> {
    let Frame {
        source,
        width,
        height,
    } = frame;
    // SAFETY: 値はどれも、範囲の中にある数。
    unsafe {
        let configuration = SCStreamConfiguration::new();
        configuration.setSourceRect(CGRect::new(
            CGPoint::new(source.x, source.y),
            CGSize::new(source.width, source.height),
        ));
        configuration.setWidth(width as usize);
        configuration.setHeight(height as usize);
        configuration.setColorSpaceName(kCGColorSpaceSRGB);
        // macOS のスクリーンショットと同じく、カーソルは写さない。
        configuration.setShowsCursor(false);
        configuration
    }
}

/// `file` の拡張子の形式で書く。書けたら `true` を返す。
///
/// データを作ってから書くと、作る場所を macOS が抱え込み、撮るたびにメモリが増えていく。
fn write(image: &CGImage, frame: Frame, file: &Path) -> bool {
    let (Some(url), Some(format)) = (url(file), ImageFormat::of(file)) else {
        return false;
    };
    let scale = f64::from(frame.width) / frame.source.width;
    // 2倍の画面で撮ったものが、貼った先で2倍の大きさに見えないようにする。
    let density = CFNumber::new_f64(72.0 * scale);
    let quality = CFNumber::new_f64(QUALITY);
    // SAFETY: キーは ImageIO が持つ定数で、値はどれも数。
    unsafe {
        let properties = CFDictionary::from_slices(
            &[
                kCGImagePropertyDPIWidth,
                kCGImagePropertyDPIHeight,
                kCGImageDestinationLossyCompressionQuality,
            ],
            &[&*density, &*density, &*quality],
        );
        let kind = CFString::from_static_str(kind(format));
        let Some(to) = CGImageDestination::with_url((*url).as_ref(), &kind, 1, None) else {
            return false;
        };
        to.add_image(image, Some(properties.as_opaque()));
        to.finalize()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shoclip_core::geometry::Rect;

    #[test]
    fn an_image_is_written_in_the_format_of_its_name() {
        let root = tempfile::tempdir().unwrap();
        let image = crate::canvas::empty(8.0, 4.0).unwrap().CGImage().unwrap();
        let frame = Frame {
            source: Rect::new(0.0, 0.0, 4.0, 2.0),
            width: 8,
            height: 4,
        };
        for (name, start) in [("a.png", b"\x89PNG".as_slice()), ("a.jpg", b"\xff\xd8\xff")] {
            let file = root.path().join(name);
            assert!(write(&image, frame, &file));
            assert!(std::fs::read(&file).unwrap().starts_with(start), "{name}");
        }
        assert!(!write(&image, frame, &root.path().join("a.mp4")));
    }
}
