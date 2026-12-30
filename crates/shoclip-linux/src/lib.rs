//! Linux で画面を撮り、MP4 と画像に書き出し、クリップボードに入れる。
//!
//! 使う側が書き分けずに済むように、`shoclip-mac` と同じ名前と形にする。Linux にないものは、いつも
//! 「できない」と答える。
#![cfg(target_os = "linux")]

pub mod capture;
pub mod clipboard;
pub mod desktop;
pub mod disk;
pub mod gif;
pub mod join;
pub mod overlay;
pub mod permission;
pub mod sheet;
pub mod shortcuts;
pub mod sound;
pub mod still;
pub mod targets;
pub mod thumbnail;
pub mod typing;

mod cast;
mod film;
mod main_thread;
mod monitors;
mod movie;
mod picture;
mod pixels;
mod portal;
mod source;

pub use main_thread::{MainThreadMarker, after, post};
pub use portal::APP;

/// GTK を使い始める前に呼ぶ。
///
/// Wayland では、窓を決めた所に置けず、範囲を選ぶ画面や赤い枠を作れない。X11 の窓なら、どちらでも置ける。環境変数で
/// 決めると、ここから開いたほかのアプリにも効いてしまう。
pub fn prepare() {
    gtk::gdk::set_allowed_backends("x11");
}

/// 初めに1回だけ呼ぶ。
pub fn start(mtm: MainThreadMarker) {
    monitors::watch(mtm);
}
