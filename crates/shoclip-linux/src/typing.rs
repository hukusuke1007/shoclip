//! 文字を打っているか。Wayland では、ほかのアプリでの入力は分からない。`Keys` に届いたものだけを数える。

use std::cell::Cell;
use std::time::{Duration, Instant};

thread_local! {
    static LAST: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// 頼んでいないキーが押された。
pub fn typed() {
    LAST.set(Some(Instant::now()));
}

/// 頼んでいないキーが、最後に押されてからの長さ。
#[must_use]
pub fn since_key() -> Duration {
    LAST.get().map_or(Duration::MAX, |at| at.elapsed())
}
