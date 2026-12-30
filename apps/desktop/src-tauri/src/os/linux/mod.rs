//! Linux。

pub mod desktop;
pub mod keys;
pub mod leave;
pub mod tray;
pub mod windows;

use std::time::Duration;

use tauri::{App, Builder, RunEvent, Wry};

pub use shoclip_linux::desktop::reduces_motion;
pub use shoclip_linux::{
    MainThreadMarker, after, capture, clipboard, disk, gif, join, overlay, permission, post,
    prepare, sheet, sound, still, targets, thumbnail, typing,
};

/// 撮る前に、自分の窓が画面から消えるのを待つ長さ。
pub const SETTLE: Duration = Duration::from_millis(150);
/// 窓の指定で撮れるか。Wayland では、ほかのアプリの窓の場所が分からない。
pub const SEES_WINDOWS: bool = false;

/// 引数がなくても、使い方を出すか。コマンドもアプリの一覧も、同じファイルを動かす。画面のない所からは、アプリを開けない。
pub fn is_command() -> bool {
    let is_missing = |name| std::env::var_os(name).is_none_or(|value| value.is_empty());
    is_missing("DISPLAY") && is_missing("WAYLAND_DISPLAY")
}

pub const fn plug(builder: Builder<Wry>) -> Builder<Wry> {
    builder
}

pub fn start(_: &mut App) {
    if let Some(mtm) = MainThreadMarker::new() {
        shoclip_linux::start(mtm);
    }
    permission::keep_in(desktop::config().join("screen-cast"));
}

/// もう一度開かれたことは、2つ目のプロセスから届く。
pub const fn is_reopened(_: &RunEvent) -> bool {
    false
}
