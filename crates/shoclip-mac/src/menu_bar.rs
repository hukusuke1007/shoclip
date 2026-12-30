//! メニューバーのアイコン。

use block2::RcBlock;
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_app_kit::{
    NSBezierPath, NSBitmapImageRep, NSColor, NSCompositingOperation, NSGraphicsContext, NSImage,
    NSRectFillUsingOperation,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGContext, CGImage};
use objc2_foundation::{NSData, NSRect};

/// 一辺の長さ（ポイント）。
const SIDE: f64 = 22.0;

/// 処理中に順に出す形。`strip` は、同じ大きさのコマを横に並べた PNG。
#[must_use]
pub fn moving(strip: &[u8]) -> Vec<Retained<NSImage>> {
    let strip = NSBitmapImageRep::imageRepWithData(&NSData::with_bytes(strip));
    let Some(strip) = strip.and_then(|strip| strip.CGImage()) else {
        return Vec::new();
    };
    let side = CGImage::height(Some(&strip));
    let frames = CGImage::width(Some(&strip)) / side.max(1);
    #[allow(clippy::cast_precision_loss)]
    let place = |at: usize| {
        let side = side as f64;
        CGRect::new(CGPoint::new(at as f64 * side, 0.0), CGSize::new(side, side))
    };
    let frame = |at| {
        let image = CGImage::with_image_in_rect(Some(&strip), place(at))?;
        let size = CGSize::new(SIDE, SIDE);
        let image = NSImage::initWithCGImage_size(NSImage::alloc(), &image, size);
        // 色は、ふだんの形と同じく macOS が決める。
        image.setTemplate(true);
        Some(image)
    };
    (0..frames).filter_map(frame).collect()
}

/// 録画中の形。カニが、ハサミの間に赤い玉を持つ。`crab` は、ふだんの形の PNG。
///
/// macOS が色を決める絵（template）には、赤を混ぜられない。代わりに、メニューバーの明るさが変わるたびに
/// 描き直される絵にして、カニを文字と同じ色で塗る。
#[must_use]
pub fn recording(crab: &'static [u8]) -> Option<Retained<NSImage>> {
    let crab = NSImage::initWithData(NSImage::alloc(), &NSData::from_vec(crab.to_vec()))?;
    let draw = RcBlock::new(move |all: NSRect| {
        let Some(context) = NSGraphicsContext::currentContext() else {
            return Bool::NO;
        };
        let context = context.CGContext();
        // 先に別の層に描く。直に塗ると、後ろのメニューバーまで染まる。
        // SAFETY: 追加の設定はない。始めた層は、すぐ下で必ず閉じる。
        unsafe { CGContext::begin_transparency_layer(Some(&context), None) };
        crab.drawInRect(all);
        NSColor::labelColor().set();
        NSRectFillUsingOperation(all, NSCompositingOperation::SourceIn);
        CGContext::end_transparency_layer(Some(&context));

        let ball = CGRect::new(CGPoint::new(8.6, 3.5), CGSize::new(4.8, 4.8));
        NSColor::systemRedColor().set();
        NSBezierPath::bezierPathWithOvalInRect(ball).fill();
        Bool::YES
    });
    let size = CGSize::new(SIDE, SIDE);
    Some(NSImage::imageWithSize_flipped_drawingHandler(
        size, true, &draw,
    ))
}
