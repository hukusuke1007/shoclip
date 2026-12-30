//! 窓の見た目。タイトルバーは、デスクトップのものを使う。

use tauri::{AppHandle, WebviewWindow, WebviewWindowBuilder, Wry};

pub const fn prepare() {}

pub const fn show_app_menu(_: &AppHandle, _: bool) {}

pub const fn stretch<'a>(
    window: WebviewWindowBuilder<'a, Wry, AppHandle>,
    _: (f64, f64),
) -> WebviewWindowBuilder<'a, Wry, AppHandle> {
    window
}

/// 窓を出す。真ん中に出すことは、作るときに決めてある。
pub fn open(window: &WebviewWindow) -> tauri::Result<()> {
    raise(window)
}

/// 手前に出す。
pub fn raise(window: &WebviewWindow) -> tauri::Result<()> {
    let window = window.clone();
    window.clone().run_on_main_thread(move || {
        if let Ok(window) = window.gtk_window() {
            shoclip_linux::desktop::raise(&window);
        }
    })
}

/// 中身に重なる、タイトルバーの高さ。
pub const fn title_height(_: &WebviewWindow) -> tauri::Result<f64> {
    Ok(0.0)
}
