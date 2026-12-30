//! 窓の見た目。

use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSWindow};
use tauri::{
    ActivationPolicy, AppHandle, LogicalPosition, TitleBarStyle, WebviewWindow,
    WebviewWindowBuilder, Wry,
};

use crate::system::is_driven;

/// 窓を出す前に呼ぶ。
pub fn prepare() {
    // 「ShoClip を非表示」の後は、戻さないと窓が見えず、前にも出せない。
    if let Some(mtm) = MainThreadMarker::new() {
        NSApplication::sharedApplication(mtm).unhideWithoutActivation();
    }
}

/// 窓がある間だけ、画面の左上にメニューを出す。macOS は、Dock に出るアプリにしかメニューを出さない。
pub fn show_app_menu(app: &AppHandle, shows: bool) {
    let policy = if shows {
        ActivationPolicy::Regular
    } else {
        ActivationPolicy::Accessory
    };
    if let Err(error) = app.set_activation_policy(policy) {
        eprintln!("アプリのメニューを切り替えられませんでした: {error}");
    }
}

/// 中身を窓の上端まで伸ばす。閉じるボタンなどを `(x, y)` に置く。タイトルは、画面の左上のメニューや
/// Mission Control に出る。
pub fn stretch<'a>(
    window: WebviewWindowBuilder<'a, Wry, AppHandle>,
    (x, y): (f64, f64),
) -> WebviewWindowBuilder<'a, Wry, AppHandle> {
    window
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(LogicalPosition::new(x, y))
}

/// 窓を、画面の真ん中に出す。
pub fn open(window: &WebviewWindow) -> tauri::Result<()> {
    window.center()?;
    window.show()?;
    if is_driven() { Ok(()) } else { raise(window) }
}

/// 手前に出す。
pub fn raise(window: &WebviewWindow) -> tauri::Result<()> {
    window.set_focus()
}

/// 中身に重なる、タイトルバーの高さ。Tauri の窓は、中身がタイトルバーの下まで広がる。
pub fn title_height(window: &WebviewWindow) -> tauri::Result<f64> {
    let window = window.ns_window()?.cast::<NSWindow>();
    // SAFETY: Tauri が持っている、生きている窓。コマンドはメインスレッドで動く。
    let window = unsafe { &*window };
    Ok(window.frame().size.height - window.contentLayoutRect().size.height)
}
