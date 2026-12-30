//! メニューバーのアイコン。

use block2::RcBlock;
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_app_kit::{
    NSBitmapImageRep, NSColor, NSCompositingOperation, NSGraphicsContext, NSImage,
    NSImageSymbolConfiguration, NSRectFillUsingOperation,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::{CGContext, CGImage};
use objc2_foundation::{NSData, NSRect, NSString};

use crate::canvas;
use crate::glyph::{AGENT, glyph};

/// 一辺の長さ（ポイント）。
const SIDE: f64 = 22.0;

/// メニューの項目の左に置く印。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// SF Symbols の名前
    Symbol(&'static str),
    Agent,
}

/// 印の一辺（ポイント）。
const MARK: f64 = 18.0;
/// 印の一辺（ピクセル）。
pub const MARK_PIXELS: u32 = 36;

/// 印を RGBA の画素にする。色はメニューが付けるので、濃さだけに意味がある。
#[must_use]
pub fn mark(mark: Mark) -> Option<Vec<u8>> {
    let image = match mark {
        Mark::Agent => glyph(AGENT, 16.0, 0.0, NSColor::blackColor()),
        Mark::Symbol(name) => {
            let name = NSString::from_str(name);
            let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(&name, None)?;
            let look = NSImageSymbolConfiguration::configurationWithPointSize_weight(13.0, 0.0);
            image.imageWithSymbolConfiguration(&look)?
        }
    };
    let side = f64::from(MARK_PIXELS);
    let canvas = canvas::empty(side, side)?;
    canvas.setSize(CGSize::new(MARK, MARK));
    let size = image.size();
    let corner = CGPoint::new((MARK - size.width) / 2.0, (MARK - size.height) / 2.0);
    canvas::paint(&canvas, || image.drawInRect(CGRect::new(corner, size)))?;
    let wide = usize::try_from(canvas.bytesPerRow()).ok()?;
    let (row, rows) = (MARK_PIXELS as usize * 4, MARK_PIXELS as usize);
    // SAFETY: 1行 `wide` バイトで、`rows` 行ある。`canvas` は、写し終えるまで残る。
    let pixels = unsafe { std::slice::from_raw_parts(canvas.bitmapData(), wide * rows) };
    let rows = pixels.chunks(wide).flat_map(|line| &line[..row]);
    Some(rows.copied().collect())
}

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

/// 録画中の、赤いカニ。`crab` は、ふだんの形の PNG。
///
/// メニューバーの明るさが変わるたびに描き直され、macOS がその明るさに合う赤を選ぶ。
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
        NSColor::systemRedColor().set();
        NSRectFillUsingOperation(all, NSCompositingOperation::SourceIn);
        CGContext::end_transparency_layer(Some(&context));
        Bool::YES
    });
    let size = CGSize::new(SIDE, SIDE);
    Some(NSImage::imageWithSize_flipped_drawingHandler(
        size, true, &draw,
    ))
}
