//! 文字を打っているか。Wayland では、ほかのアプリでの入力は分からない。

use std::time::Duration;

/// 最後にキーが押されてからの長さ。いつも打っている途中とみなし、ほかのアプリのキーを奪わない。
#[must_use]
pub const fn since_key() -> Duration {
    Duration::ZERO
}
