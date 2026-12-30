//! macOS で画面を撮り、MP4 と GIF に書き出し、クリップボードに入れる。
#![cfg(target_os = "macos")]

pub mod capture;
pub mod clipboard;
pub mod disk;
pub mod gif;
pub mod overlay;
pub mod permission;
pub mod sheet;
pub mod thumbnail;

mod dictionary;
mod video;
