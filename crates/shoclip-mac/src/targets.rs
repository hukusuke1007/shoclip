//! エージェントに見せる、画面と窓の一覧。

use objc2_core_foundation::{CFDictionary, CFNumber, CFRetained, CFString, CFType, CGRect};
use objc2_core_graphics::{
    CGRectMakeWithDictionaryRepresentation, CGWindowListCopyWindowInfo, CGWindowListOption,
    kCGWindowAlpha, kCGWindowBounds, kCGWindowLayer,
};
use shoclip_core::geometry::Rect;
use shoclip_core::places::{Display, Window};
use shoclip_core::trouble::Trouble;

use crate::still::screens;

/// これより小さい窓は、画面の隅に出る部品など、選んでも意味のないもの。
const MIN_SIDE: f64 = 40.0;

/// 今の画面と、開いている窓。並びは決まっていない。返事を待つので、画面のスレッドから呼ばない。
///
/// # Errors
/// 画面収録の許可がないときなど。
pub fn all() -> Result<(Vec<Display>, Vec<Window>), Trouble> {
    let screens = screens()?;
    let own = i32::try_from(std::process::id()).unwrap_or(0);
    // SAFETY: 今の画面の一覧から取った、有効なオブジェクトに値を聞くだけ。
    unsafe {
        let displays = screens.displays();
        let displays = displays.iter().map(|display| Display {
            id: display.displayID(),
            place: place(display.frame()),
        });
        let windows = screens.windows();
        let windows = windows.iter().filter_map(|window| {
            let app = window.owningApplication()?;
            let place = place(window.frame());
            // 層が 0 でないのは、メニューバー、Dock、通知など。
            let is_plain = window.isOnScreen()
                && window.windowLayer() == 0
                && app.processID() != own
                && place.width >= MIN_SIDE
                && place.height >= MIN_SIDE;
            is_plain.then(|| Window {
                id: window.windowID(),
                app: app.applicationName().to_string(),
                bundle: app.bundleIdentifier().to_string(),
                title: window
                    .title()
                    .map(|title| title.to_string())
                    .unwrap_or_default(),
                place,
            })
        });
        Ok((displays.collect(), windows.collect()))
    }
}

/// `window` の手前にある窓の場所。向こうが透ける窓と、メニューバーや通知などは除く。
#[must_use]
pub fn covers(window: u32) -> Vec<Rect> {
    let above = CGWindowListOption::OptionOnScreenAboveWindow;
    let Some(windows) = CGWindowListCopyWindowInfo(above, window) else {
        return Vec::new();
    };
    // SAFETY: 中身はどれも、文字列をキーにした辞書。
    let windows = unsafe { windows.cast_unchecked::<CFDictionary<CFString, CFType>>() };
    let read = |window: CFRetained<CFDictionary<CFString, CFType>>| {
        let number = |name| window.get(name)?.downcast::<CFNumber>().ok()?.as_f64();
        // SAFETY: どれも、CoreGraphics が持つ決まった名前。
        let (layer, alpha, bounds) = unsafe {
            (
                number(kCGWindowLayer)?,
                number(kCGWindowAlpha)?,
                window
                    .get(kCGWindowBounds)?
                    .downcast::<CFDictionary>()
                    .ok()?,
            )
        };
        let mut rect = CGRect::ZERO;
        // SAFETY: 渡すのは、範囲を表す辞書と、書き込める場所。
        let is_read =
            unsafe { CGRectMakeWithDictionaryRepresentation(Some(&bounds), &raw mut rect) };
        (is_read && layer == 0.0 && alpha == 1.0).then(|| place(rect))
    };
    windows.iter().filter_map(read).collect()
}

const fn place(rect: CGRect) -> Rect {
    Rect::new(
        rect.origin.x,
        rect.origin.y,
        rect.size.width,
        rect.size.height,
    )
}
