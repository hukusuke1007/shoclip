//! macOS で画面を撮り、MP4、GIF、画像に書き出し、クリップボードに入れる。
#![cfg(target_os = "macos")]

pub mod capture;
pub mod clipboard;
pub mod disk;
pub mod gif;
pub mod join;
pub mod menu_bar;
pub mod menu_motion;
pub mod overlay;
pub mod permission;
pub mod sheet;
pub mod sound;
pub mod still;
pub mod system_keys;
pub mod targets;
pub mod thumbnail;
pub mod typing;

mod canvas;
mod dictionary;
mod glyph;
mod video;
mod writer;
