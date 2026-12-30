//! メニューバーのアイコンの見た目。

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSFont, NSImage, NSStatusBarButton};
use shoclip_mac::{menu_bar, menu_motion};
use tauri::image::Image;
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{Wry, include_image};

/// 項目の `id` のうち、まだ何も撮っていないときの、選べないもの
use crate::tray::NOTHING;

const CLIP: Image<'_> = include_image!("icons/tray-clip.png");
/// 録画中の形の元にする
const CRAB: &[u8] = include_bytes!("../../../icons/tray-clip.png");
/// 処理中に順に出す形を、横に並べたもの
const CRAB_MOVING: &[u8] = include_bytes!("../../../icons/tray-clip-moving.png");

/// 1つだけ録画しているときは、アイコンを押すと止まるか。
pub const STOPS_BY_CLICK: bool = true;
/// メニューに、項目のキーを書くか。
pub const SHOWS_KEYS: bool = true;
/// 窓を使っている間、画面の左上にメニューを出すか。
pub const HAS_APP_MENU: bool = true;

thread_local! {
    static MOVING: Vec<Retained<NSImage>> = menu_bar::moving(CRAB_MOVING);
}

pub fn dress(tray: TrayIconBuilder<Wry>) -> TrayIconBuilder<Wry> {
    tray.icon_templated(CLIP)
}

pub fn made(tray: &TrayIcon) -> tauri::Result<()> {
    // 1秒ごとに幅が変わって、隣のアイコンが動くのを防ぐ。
    with_button(tray, |button| {
        button.setFont(Some(&NSFont::monospacedDigitSystemFontOfSize_weight(
            0.0, 0.0,
        )));
    })?;
    tray.with_inner_tray_icon(|tray| {
        if let (Some(item), Some(mtm)) = (tray.ns_status_item(), MainThreadMarker::new()) {
            menu_motion::follow(item, mtm);
        }
    })
}

fn with_button(
    tray: &TrayIcon,
    change: impl FnOnce(&NSStatusBarButton) + Send + 'static,
) -> tauri::Result<()> {
    tray.with_inner_tray_icon(|tray| {
        let item = tray.ns_status_item().zip(MainThreadMarker::new());
        if let Some(button) = item.and_then(|(item, mtm)| item.button(mtm)) {
            change(&button);
        }
    })
}

/// 何もしていないときの形。
pub fn rest(tray: &TrayIcon) -> tauri::Result<()> {
    tray.set_icon_templated(Some(CLIP))
}

/// 録画中の形。
pub fn recording(tray: &TrayIcon) -> tauri::Result<()> {
    with_button(tray, |button| {
        if let Some(image) = menu_bar::recording(CRAB) {
            button.setImage(Some(&image));
        }
    })
}

/// 処理中の `frame` 番目の形。
pub fn moving(tray: &TrayIcon, frame: usize) -> tauri::Result<()> {
    with_button(tray, move |button| {
        MOVING.with(|frames| {
            if let Some(image) = frames.get(frame) {
                button.setImage(Some(image));
            }
        });
    })
}

/// 項目の左に置く印。項目の `id` で決める。
pub fn mark(id: &str) -> Option<Image<'static>> {
    let symbol = match id {
        "shoot" => "camera.viewfinder",
        "record" => "record.circle",
        "stop" => "stop.circle",
        "save" => "square.and.arrow.down",
        "reveal" => "folder",
        NOTHING => "photo.on.rectangle",
        "update" => "arrow.down.circle",
        "settings" => "gearshape",
        "quit" => "power",
        _ => return None,
    };
    let side = menu_bar::MARK_PIXELS;
    menu_bar::mark(symbol).map(|pixels| Image::new_owned(pixels, side, side))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moving_crab_has_every_frame() {
        let frames = menu_bar::moving(CRAB_MOVING).len();

        assert_eq!(frames, shoclip_core::motion::FRAMES as usize);
    }

    #[test]
    fn every_item_has_a_visible_mark() {
        for id in [
            "stop", "shoot", "record", "save", "reveal", NOTHING, "update", "settings", "quit",
        ] {
            let mark = mark(id).unwrap_or_else(|| panic!("{id} の印がない"));
            let inked = mark.rgba().chunks(4).filter(|pixel| pixel[3] > 0);
            assert!(inked.count() > 50, "{id}");
        }
    }
}
