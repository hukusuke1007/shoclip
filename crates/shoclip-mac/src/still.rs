//! 画面の範囲を、1枚の PNG にする。

use std::path::Path;
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2_core_foundation::{CFDictionary, CFNumber, CFString, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGImage, kCGColorSpaceSRGB};
use objc2_foundation::NSError;
use objc2_image_io::{CGImageDestination, kCGImagePropertyDPIHeight, kCGImagePropertyDPIWidth};
use objc2_screen_capture_kit::{
    SCContentFilter, SCScreenshotManager, SCShareableContent, SCStreamConfiguration,
};
use shoclip_core::geometry::Frame;

use crate::capture::{Held, describe, everything_but_us};
use crate::clipboard::url;
use crate::thumbnail::Thumbnail;

/// 許可の確認などで、返事が来ないことがある。
const LIMIT: Duration = Duration::from_secs(10);

/// 撮って `file` に書き、縮小画像を返す。返事を待つので、画面のスレッドから呼ばない。
///
/// # Errors
/// 撮れないか、書けないとき。
pub fn take(display: u32, frame: Frame, file: &Path) -> Result<Option<Thumbnail>, String> {
    let screens = screens()?;
    let filter = everything_but_us(&screens, display)?;
    let image = shoot(&filter, &configuration(frame))?;
    if !write(&image, frame, file) {
        return Err("ファイルに書けませんでした".into());
    }
    Ok(Thumbnail::shrink(&image))
}

fn screens() -> Result<Retained<SCShareableContent>, String> {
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
) -> Result<Retained<CGImage>, String> {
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

fn wait<T>(answer: &Receiver<Result<Held<T>, String>>) -> Result<T, String> {
    let answer = answer.recv_timeout(LIMIT);
    let held = answer.map_err(|_| "画面を撮れませんでした")??;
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

/// PNG で書く。書けたら `true` を返す。
///
/// データを作ってから書くと、作る場所を macOS が抱え込み、撮るたびにメモリが増えていく。
fn write(image: &CGImage, frame: Frame, file: &Path) -> bool {
    let (Some(url), scale) = (url(file), f64::from(frame.width) / frame.source.width) else {
        return false;
    };
    // 2倍の画面で撮ったものが、貼った先で2倍の大きさに見えないようにする。
    let density = CFNumber::new_f64(72.0 * scale);
    // SAFETY: キーは ImageIO が持つ定数で、値はどちらも数。
    unsafe {
        let properties = CFDictionary::from_slices(
            &[kCGImagePropertyDPIWidth, kCGImagePropertyDPIHeight],
            &[&*density, &*density],
        );
        let png = CFString::from_static_str("public.png");
        let Some(to) = CGImageDestination::with_url((*url).as_ref(), &png, 1, None) else {
            return false;
        };
        to.add_image(image, Some(properties.as_opaque()));
        to.finalize()
    }
}
