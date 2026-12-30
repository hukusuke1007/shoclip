//! メニューバーのアイコン。

use block2::RcBlock;
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_app_kit::{
    NSBezierPath, NSColor, NSCompositingOperation, NSGraphicsContext, NSImage,
    NSRectFillUsingOperation,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::CGContext;
use objc2_foundation::{NSData, NSRect};

/// 一辺の長さ（ポイント）。
const SIDE: f64 = 22.0;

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
