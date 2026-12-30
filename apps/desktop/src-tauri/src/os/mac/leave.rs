//! ログアウト、再起動、アクティビティモニタからの終了。
//!
//! Tauri は、その頼みを待たせる方法を持たないので、AppKit の `applicationShouldTerminate:` を足す。

use objc2::ffi::class_addMethod;
use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
use objc2::{MainThreadMarker, msg_send, sel};
use objc2_app_kit::{NSApplication, NSApplicationTerminateReply};
use tauri::AppHandle;

use crate::leave::is_asked;

pub fn listen(_: &AppHandle, mtm: MainThreadMarker) {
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
    if is_asked() {
        NSApplicationTerminateReply::TerminateNow
    } else {
        NSApplicationTerminateReply::TerminateLater
    }
}

/// 待たせていた頼みに答える。`false` なら、ログアウトの途中でも止まる。
pub fn answer(leaves: bool, _: &AppHandle, mtm: MainThreadMarker) {
    NSApplication::sharedApplication(mtm).replyToApplicationShouldTerminate(leaves);
}
