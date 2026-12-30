//! macOS。

pub mod desktop;
pub mod keys;
pub mod leave;
pub mod tray;
pub mod windows;

use std::time::Duration;

use dispatch2::{DispatchQueue, DispatchTime};
use objc2_app_kit::NSWorkspace;
use tauri::{ActivationPolicy, App, Builder, RunEvent, Wry};

pub use objc2::MainThreadMarker;
pub use shoclip_mac::{
    capture, clipboard, disk, gif, join, overlay, permission, sheet, sound, still, targets,
    thumbnail, typing,
};

/// 撮る前に、自分の窓が画面から消えるのを待つ長さ。撮るときに自分の窓を除けるので、待たない。
pub const SETTLE: Duration = Duration::ZERO;
/// 窓の指定で撮れるか。
pub const SEES_WINDOWS: bool = true;

/// 画面を使い始める前に呼ぶ。
pub const fn prepare() {}

/// 引数がなくても、使い方を出すか。インストールすると、コマンドはアプリの実行ファイルへのリンクになる。
pub fn is_command() -> bool {
    std::env::current_exe().is_ok_and(|exe| exe.is_symlink())
}

pub fn plug(builder: Builder<Wry>) -> Builder<Wry> {
    builder
        // 起動しただけで、使っているアプリからフォーカスを奪わない。窓を出すときは、自分で前に出る。
        .activate_ignoring_other_apps(false)
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
}

pub fn start(app: &mut App) {
    app.set_activation_policy(ActivationPolicy::Accessory);
}

/// Finder や Dock から、もう一度開かれたか。
pub const fn is_reopened(event: &RunEvent) -> bool {
    matches!(event, RunEvent::Reopen { .. })
}

/// 画面のスレッドで、いつも後で動かす。
pub fn post(work: impl FnOnce() + Send + 'static) {
    DispatchQueue::main().exec_async(work);
}

pub fn after(wait: Duration, work: impl FnOnce() + Send + 'static) {
    if let Ok(when) = DispatchTime::try_from(wait) {
        let _ = DispatchQueue::main().after(when, work);
    }
}

/// 画面の動きを減らす設定か。
pub fn reduces_motion() -> bool {
    NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}
