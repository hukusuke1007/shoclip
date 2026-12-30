//! 画面に出さずに描く場所。

use objc2::AnyThread;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSBitmapImageRep, NSDeviceRGBColorSpace, NSGraphicsContext, NSImageInterpolation,
};

pub fn empty(width: f64, height: f64) -> Option<Retained<NSBitmapImageRep>> {
    // SAFETY: 画素を置く場所は、AppKit が用意する。
    unsafe {
        #[allow(clippy::cast_possible_truncation)]
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(), std::ptr::null_mut(), width as isize, height as isize,
            8, 4, true, false, NSDeviceRGBColorSpace, 0, 32,
        )
    }
}

/// `draw` の間、AppKit の描画の行き先を `canvas` にする。
pub fn paint(canvas: &NSBitmapImageRep, draw: impl FnOnce()) -> Option<()> {
    let context = NSGraphicsContext::graphicsContextWithBitmapImageRep(canvas)?;
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&context));
    context.setImageInterpolation(NSImageInterpolation::High);
    draw();
    context.flushGraphics();
    NSGraphicsContext::restoreGraphicsState_class();
    Some(())
}
