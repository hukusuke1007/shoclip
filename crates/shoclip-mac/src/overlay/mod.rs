//! 画面の上に重ねて出すもの。範囲の選択、録画中の枠、停止ボタンと知らせ。
//!
//! WebView を使わず AppKit で描く。ショートカットを押してすぐ出せて、待っている間のメモリも要らない。
//! どの窓も、使っているアプリからフォーカスを奪わない。奪うと、止めた後の ⌘V がそのアプリに届かない。

mod card;
mod crab;
mod cursor;
mod edge;
mod frame;
mod glass;
mod grip;
mod handle;
mod hud;
mod parts;
mod player;
mod screen;
mod selection;

pub use frame::Frame;
pub use hud::{Content, Hud, Message, Mood, Place, Press, Spot};
pub use player::Film;
pub use screen::Screen;
pub use selection::{Choice, Selection};

#[doc(hidden)]
pub use handle::draw_catch;
#[doc(hidden)]
pub use hud::{cursor_at, draw as draw_hud, part_at};
#[doc(hidden)]
pub use parts::stay_behind;
#[doc(hidden)]
pub use selection::draw as draw_selection;
