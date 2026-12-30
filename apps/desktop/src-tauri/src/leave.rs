//! 終了。録画中なら、保存が終わるのを待つ。
//!
//! メニューの「終了」のほかに、ログアウト、再起動、アクティビティモニタからも頼まれる。Tauri は、
//! その頼みを待たせる方法を持たないので、AppKit の `applicationShouldTerminate:` を足す。

use std::sync::atomic::{AtomicBool, Ordering};

use objc2::ffi::class_addMethod;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{MainThreadMarker, msg_send, sel};
use objc2_app_kit::{NSApplication, NSApplicationTerminateReply};
use tauri::AppHandle;

use crate::control::{Signal, post};

static IS_BUSY: AtomicBool = AtomicBool::new(false);
/// macOS が、終わってよいかの返事を待っている
static IS_ASKED: AtomicBool = AtomicBool::new(false);

/// 録画や保存の途中かどうかを伝えておく。
pub fn set_busy(is_busy: bool) {
    IS_BUSY.store(is_busy, Ordering::Relaxed);
}

pub fn is_busy() -> bool {
    IS_BUSY.load(Ordering::Relaxed)
}

pub fn listen(mtm: MainThreadMarker) {
    let Some(delegate) = NSApplication::sharedApplication(mtm).delegate() else {
        return;
    };
    type Reply =
        unsafe extern "C-unwind" fn(&AnyObject, Sel, &AnyObject) -> NSApplicationTerminateReply;
    // SAFETY: 引数と返す値は、`applicationShouldTerminate:` の決まりと型の文字列に合わせてある。
    // すでにあれば、`class_addMethod` は何も変えない。
    unsafe {
        let class: *const AnyClass = msg_send![&*delegate, class];
        let reply = std::mem::transmute::<Reply, Imp>(should_leave);
        let types = c"Q@:@".as_ptr();
        class_addMethod(
            class.cast_mut(),
            sel!(applicationShouldTerminate:),
            reply,
            types,
        );
    }
}

unsafe extern "C-unwind" fn should_leave(
    _: &AnyObject,
    _: Sel,
    _: &AnyObject,
) -> NSApplicationTerminateReply {
    if !is_busy() {
        return NSApplicationTerminateReply::TerminateNow;
    }
    IS_ASKED.store(true, Ordering::Relaxed);
    post(Signal::Quit);
    NSApplicationTerminateReply::TerminateLater
}

/// 終わる。
pub fn leave(app: &AppHandle, mtm: MainThreadMarker) {
    if IS_ASKED.swap(false, Ordering::Relaxed) {
        NSApplication::sharedApplication(mtm).replyToApplicationShouldTerminate(true);
    } else {
        app.exit(0);
    }
}

/// 終わるのをやめる。ログアウトの途中なら、それも止まる。
pub fn stay(mtm: MainThreadMarker) {
    if IS_ASKED.swap(false, Ordering::Relaxed) {
        NSApplication::sharedApplication(mtm).replyToApplicationShouldTerminate(false);
    }
}
