//! エージェントに見せる、画面と窓の一覧。

use shoclip_core::geometry::Rect;
use shoclip_core::places::{Display, Window};
use shoclip_core::trouble::Trouble;

use crate::still::screens;

/// これより小さい窓は、画面の隅に出る部品など、選んでも意味のないもの。
const MIN_SIDE: f64 = 40.0;

/// 今の画面と、開いている窓。どちらも、主な画面と手前の窓が先。返事を待つので、画面のスレッドから呼ばない。
///
/// # Errors
/// 画面収録の許可がないときなど。
pub fn all() -> Result<(Vec<Display>, Vec<Window>), Trouble> {
    let screens = screens()?;
    let own = i32::try_from(std::process::id()).unwrap_or(0);
    let place = |rect: objc2_core_foundation::CGRect| {
        Rect::new(
            rect.origin.x,
            rect.origin.y,
            rect.size.width,
            rect.size.height,
        )
    };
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
