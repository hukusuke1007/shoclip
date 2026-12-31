//! 画面の上に重ねて出すもの。範囲の選択、録画中の枠、停止ボタンと知らせ。
//!
//! Wayland では、アプリが窓の場所を決められず、ほかの窓の手前にも出せない。XWayland の、ウインドウマネージャーを
//! 通さない窓を使うと、どちらもできる。使っているアプリからフォーカスも奪わない。
//!
//! 自分の窓だけを録画から外す方法はない。撮る範囲に重ねないようにする。

mod bar;
mod cancel;
mod card;
mod crab;
mod drag;
mod frame;
mod hud;
mod keys;
mod pane;
mod pen;
mod player;
mod pointed;
mod screen;
mod selection;

pub use frame::Frame;
pub use hud::{Content, Film, Hud, Message, Mood, Place, Press, Spot};
pub use keys::{Key, Keys, key};
pub use screen::Screen;
pub use selection::{Choice, Selection};
