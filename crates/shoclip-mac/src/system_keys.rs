//! macOS のスクリーンショットが使っているキー。

use std::ptr::NonNull;

use objc2::MainThreadMarker;
use objc2_core_foundation::{
    CFArray, CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType,
};
use shoclip_core::shortcut::Shortcut;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn CopySymbolicHotKeys(keys: *mut *mut CFArray) -> i32;
}

/// `shortcut` を、macOS のスクリーンショットが使っているか。利用者が、割り当てを変えたり切ったりしていることがある。
///
/// 使っている間は macOS が先に受け取り、このアプリには届かない。
#[must_use]
pub fn is_used_by_capture(shortcut: &Shortcut, _main: MainThreadMarker) -> bool {
    let code = match shortcut.key.as_str() {
        "Digit3" => 20,
        "Digit4" => 21,
        "Digit5" => 23,
        _ => return false,
    };
    // Carbon の修飾キーの値。
    let held = [
        (shortcut.command, 0x100),
        (shortcut.shift, 0x200),
        (shortcut.option, 0x800),
        (shortcut.control, 0x1000),
    ];
    let held: i64 = held
        .iter()
        .filter(|(is_held, _)| *is_held)
        .map(|(_, mask)| mask)
        .sum();
    enabled().contains(&(code, held))
}

/// オンになっている、macOS のキーと修飾キー。
fn enabled() -> Vec<(i64, i64)> {
    let mut keys = std::ptr::null_mut();
    // SAFETY: `keys` は、受け取る間ずっと有効な場所。スレッドをまたげない関数で、呼ぶのはメインスレッドだけ。
    let status = unsafe { CopySymbolicHotKeys(&raw mut keys) };
    let Some(keys) = NonNull::new(keys).filter(|_| status == 0) else {
        return Vec::new();
    };
    // SAFETY: 名前に Copy が付く関数が返した、自分が片付ける値。
    let keys = unsafe { CFRetained::from_raw(keys) };
    // SAFETY: 中身はどれも、文字列をキーにした辞書。
    let keys = unsafe { keys.cast_unchecked::<CFDictionary<CFString, CFType>>() };
    let read = |key: CFRetained<CFDictionary<CFString, CFType>>| {
        let value = |name| key.get(&CFString::from_static_str(name));
        let number = |name| value(name)?.downcast::<CFNumber>().ok()?.as_i64();
        let is_on = value("kHISymbolicHotKeyEnabled")?
            .downcast::<CFBoolean>()
            .ok()?;
        is_on.as_bool().then_some((
            number("kHISymbolicHotKeyCode")?,
            number("kHISymbolicHotKeyModifiers")?,
        ))
    };
    keys.iter().filter_map(read).collect()
}
