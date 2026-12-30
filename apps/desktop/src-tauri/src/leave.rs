//! 終了。録画中なら、保存が終わるのを待つ。
//!
//! メニューの「終了」のほかに、ログアウトや再起動のときに、OS からも頼まれる。

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::AppHandle;

use crate::control::{Signal, post};
use crate::os::{self, MainThreadMarker};

static IS_BUSY: AtomicBool = AtomicBool::new(false);
/// OS が、終わってよいかの返事を待っている
static IS_ASKED: AtomicBool = AtomicBool::new(false);

/// 録画や保存の途中かどうかを伝えておく。
pub fn set_busy(is_busy: bool) {
    IS_BUSY.store(is_busy, Ordering::Relaxed);
}

pub fn is_busy() -> bool {
    IS_BUSY.load(Ordering::Relaxed)
}

/// OS から終わるように頼まれた。すぐに終わってよければ `true` を返す。`false` なら、保存が終わってから答える。
pub fn is_asked() -> bool {
    if !is_busy() {
        return true;
    }
    IS_ASKED.store(true, Ordering::Relaxed);
    post(Signal::Quit);
    false
}

/// 終わる。
pub fn leave(app: &AppHandle, mtm: MainThreadMarker) {
    if IS_ASKED.swap(false, Ordering::Relaxed) {
        os::leave::answer(true, app, mtm);
    } else {
        app.exit(0);
    }
}

/// 終わるのをやめる。
pub fn stay(app: &AppHandle, mtm: MainThreadMarker) {
    if IS_ASKED.swap(false, Ordering::Relaxed) {
        os::leave::answer(false, app, mtm);
    }
}
