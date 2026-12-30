//! 設定と許可の窓。閉じたら捨てて、WebView のメモリを空ける。

use std::sync::Arc;

use objc2_app_kit::NSWindow;
use shoclip_mac::permission;
use shoclip_service::Service;
use tauri::{AppHandle, LogicalSize, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::{system, tray};

const SETTINGS: &str = "settings";
const PERMISSION: &str = "permission";

pub fn show_settings(app: &AppHandle) {
    let title = &app.state::<Arc<Service>>().texts().settings.title;
    show(app, SETTINGS, SETTINGS, title, 420.0);
}

pub fn show_permission(app: &AppHandle) {
    show(app, PERMISSION, permission_page(), "ShoClip", 400.0);
}

fn permission_page() -> &'static str {
    if system::has_asked() {
        "reopen"
    } else {
        PERMISSION
    }
}

/// 言語を変えたとき。設定の窓の中は、画面が自分で変える。
pub fn translate(app: &AppHandle) -> tauri::Result<()> {
    app.set_menu(tray::app_menu(app)?)?;
    if let Some(window) = app.get_webview_window(SETTINGS) {
        window.set_title(&app.state::<Arc<Service>>().texts().settings.title)?;
    }
    if let Some(window) = app.get_webview_window(PERMISSION) {
        let page = permission_page();
        window.eval(format!("location.hash = '{page}'; location.reload()"))?;
    }
    Ok(())
}

/// 初めて起動したとき。
pub fn show_first(app: &AppHandle) {
    if permission::is_allowed() {
        show_settings(app);
    } else {
        show_permission(app);
    }
}

pub fn close_permission(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(PERMISSION) {
        let _ = window.close();
    }
}

fn show(app: &AppHandle, label: &str, page: &str, title: &str, width: f64) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.set_focus();
        return;
    }
    let url = WebviewUrl::App(format!("index.html#{page}").into());
    // 高さは、中身が描けてから `fit` で合わせ、それまでは出さない。
    let made = WebviewWindowBuilder::new(app, label, url)
        .title(title)
        .inner_size(width, 100.0)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .visible(false)
        .focused(!system::is_driven())
        .always_on_bottom(system::is_driven())
        .build();
    if let Err(error) = made {
        eprintln!("窓を作れませんでした: {error}");
    }
}

/// 窓の高さを中身に合わせ、まだ出していなければ出す。
#[tauri::command]
pub fn fit(window: WebviewWindow, height: f64) -> tauri::Result<()> {
    let width = window
        .inner_size()?
        .to_logical::<f64>(window.scale_factor()?)
        .width;
    let height = height.clamp(80.0, 600.0) + title_height(&window)?;
    window.set_size(LogicalSize::new(width, height))?;
    if !window.is_visible()? {
        window.center()?;
        window.show()?;
        if !system::is_driven() {
            window.set_focus()?;
        }
    }
    Ok(())
}

/// Tauri の窓は、中身がタイトルバーの下まで広がる。隠れる分だけ高くする。
fn title_height(window: &WebviewWindow) -> tauri::Result<f64> {
    let window = window.ns_window()?.cast::<NSWindow>();
    // SAFETY: Tauri が持っている、生きている窓。コマンドはメインスレッドで動く。
    let window = unsafe { &*window };
    Ok(window.frame().size.height - window.contentLayoutRect().size.height)
}
