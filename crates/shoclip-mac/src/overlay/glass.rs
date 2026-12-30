//! 知らせの面。後ろのアプリが透けるガラスにする。

use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker, available};
use objc2_app_kit::{
    NSAppearance, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSApplication, NSColor,
    NSGlassEffectView, NSImage, NSVisualEffectBlendingMode, NSVisualEffectMaterial,
    NSVisualEffectState, NSVisualEffectView,
};
use objc2_core_foundation::CGSize;
use objc2_core_graphics::CGImage;
use objc2_foundation::NSArray;
use shoclip_core::geometry::Rect;

use super::parts::{Boxed, Color, Paint, bends, edge, fill, rect};
use crate::canvas::{empty, paint};

/// 面の明るさと、その上の文字の色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tone {
    Light,
    Dark,
}

impl Tone {
    /// 写真の明るさに合わせる。知らせは撮った範囲のそばに出るので、後ろのアプリにも合う。写真がなければ、macOS の外観に合わせる。
    pub fn of(photo: Option<&CGImage>, mtm: MainThreadMarker) -> Self {
        let is_light = photo.and_then(brightness).map_or_else(
            || {
                let now = NSApplication::sharedApplication(mtm).effectiveAppearance();
                // SAFETY: macOS が持つ定数を読むだけ。
                let (light, dark) = unsafe { (NSAppearanceNameAqua, NSAppearanceNameDarkAqua) };
                let names = NSArray::from_slice(&[light, dark]);
                now.bestMatchFromAppearancesWithNames(&names).as_deref() != Some(dark)
            },
            |brightness| brightness > 0.5,
        );
        if is_light { Self::Light } else { Self::Dark }
    }

    /// 文字と印
    pub const fn ink(self) -> Color {
        match self {
            Self::Light => Color::DARK,
            Self::Dark => Color::WHITE,
        }
    }

    /// 写真に載せる面と、写真の後ろの面
    pub const fn paper(self) -> Color {
        match self {
            Self::Light => Color::WHITE,
            Self::Dark => Color::DARK,
        }
    }

    /// 進み具合や再生の位置の、まだの所
    pub fn track(self) -> Retained<NSColor> {
        self.ink().fade(0.28)
    }

    fn rim(self) -> Retained<NSColor> {
        self.ink().fade(match self {
            Self::Light => 0.16,
            Self::Dark => 0.28,
        })
    }

    /// 面のないボタン。マウスを載せると、薄く色が付く。
    pub fn button(self, radius: f64) -> Paint {
        Paint {
            face: NSColor::clearColor(),
            hover: self.ink().fade(0.14),
            ink: self.ink(),
            radius,
        }
    }
}

/// 0 が黒、1 が白。
fn brightness(image: &CGImage) -> Option<f64> {
    const SIDE: i32 = 8;
    let side = f64::from(SIDE);
    let canvas = empty(side, side)?;
    let image = NSImage::initWithCGImage_size(NSImage::alloc(), image, CGSize::new(side, side));
    paint(&canvas, || {
        image.drawInRect(rect(Rect::new(0.0, 0.0, side, side)));
    })?;
    let dots = (0..SIDE * SIDE).filter_map(|at| {
        let dot = canvas.colorAtX_y((at % SIDE) as isize, (at / SIDE) as isize)?;
        Some(0.3f64.mul_add(
            dot.redComponent(),
            0.59f64.mul_add(dot.greenComponent(), 0.11 * dot.blueComponent()),
        ))
    });
    Some(dots.sum::<f64>() / (side * side))
}

/// 後ろのアプリが透ける面。中身は、返した面に載せる。
pub(super) fn pane(place: Rect, radius: f64, tone: Tone, mtm: MainThreadMarker) -> Retained<Boxed> {
    let whole = rect(Rect::new(0.0, 0.0, place.width, place.height));
    let pane = Boxed::new(place, mtm);
    // SAFETY: macOS が持つ定数を読むだけ。
    let look = NSAppearance::appearanceNamed(unsafe {
        match tone {
            Tone::Light => NSAppearanceNameAqua,
            Tone::Dark => NSAppearanceNameDarkAqua,
        }
    });
    if available!(macos = 26.0) {
        let glass = NSGlassEffectView::new(mtm);
        glass.setFrame(whole);
        glass.setCornerRadius(radius);
        set_look(&glass, look.as_deref());
        bends::fill(&glass);
        pane.addSubview(&glass);
    } else {
        let blur = NSVisualEffectView::new(mtm);
        blur.setFrame(whole);
        blur.setMaterial(NSVisualEffectMaterial::Popover);
        blur.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        blur.setState(NSVisualEffectState::Active);
        blur.setWantsLayer(true);
        if let Some(layer) = blur.layer() {
            layer.setCornerRadius(radius);
            layer.setMasksToBounds(true);
        }
        set_look(&blur, look.as_deref());
        bends::fill(&blur);
        pane.addSubview(&blur);
    }
    // 白い画面の上の暗いガラスは灰色になり、白い文字が読みにくい。黒を薄く重ねる。
    let shade = match tone {
        Tone::Light => Color::WHITE.fade(0.2),
        Tone::Dark => Color::DARK.fade(0.4),
    };
    let film = Boxed::new(Rect::new(0.0, 0.0, place.width, place.height), mtm);
    fill(&film, &shade, radius);
    edge(&film, &tone.rim(), 1.0);
    bends::fill(&film);
    pane.addSubview(&film);
    pane
}

fn set_look(view: &objc2_app_kit::NSView, look: Option<&NSAppearance>) {
    use objc2_app_kit::NSAppearanceCustomization;
    view.setAppearance(look);
}

/// 写真に載せる面。写真は透かさず、薄く見せる。
pub(super) fn chip(place: Rect, radius: f64, tone: Tone, mtm: MainThreadMarker) -> Retained<Boxed> {
    let chip = Boxed::new(place, mtm);
    fill(&chip, &tone.paper().fade(0.82), radius);
    edge(&chip, &tone.rim(), 1.0);
    chip
}

#[cfg(test)]
mod tests {
    use super::*;

    fn photo(color: Color) -> Tone {
        let canvas = empty(40.0, 30.0).unwrap();
        paint(&canvas, || {
            color.ns().setFill();
            objc2_app_kit::NSRectFill(rect(Rect::new(0.0, 0.0, 40.0, 30.0)));
        });
        let image = canvas.CGImage().unwrap();
        let brightness = brightness(&image).unwrap();
        if brightness > 0.5 {
            Tone::Light
        } else {
            Tone::Dark
        }
    }

    #[test]
    fn the_glass_follows_the_brightness_of_the_photo() {
        assert_eq!(photo(Color(0xf2_f2f0)), Tone::Light);
        assert_eq!(photo(Color(0x1c_1c1e)), Tone::Dark);
        // 青は、赤や緑と同じ強さでも暗く見える
        assert_eq!(photo(Color(0x00_00ff)), Tone::Dark);
        assert_eq!(photo(Color(0x60_ff60)), Tone::Light);
    }
}
