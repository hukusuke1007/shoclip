//! 使っているアプリの入力欄を見分け、そこに貼り付ける。
//!
//! 読むのは部品の種類とクラス名だけで、入力した中身は読まない。`AXManualAccessibility` も立てない。
//! 立てると、VS Code がスクリーンリーダー用の案内を出す。

use std::ffi::CStr;
use std::ptr::NonNull;
use std::thread;
use std::time::Duration;

use objc2_app_kit::NSWorkspace;
use objc2_application_services::{
    AXError, AXIsProcessTrusted, AXIsProcessTrustedWithOptions, AXUIElement,
    kAXTrustedCheckOptionPrompt,
};
use objc2_core_foundation::{CFArray, CFBoolean, CFDictionary, CFRetained, CFString, CFType};
use objc2_core_graphics::{CGEvent, CGEventFlags};
use shoclip_core::attach::{Field, Place};

/// 相手が答えないときに待つ秒数。
const LIMIT: f32 = 0.5;
/// 親をたどる数の上限。
const DEEPEST: usize = 80;
/// 部品がそろうのを待つ回数と間隔。
const TRIES: u32 = 5;
const WAIT: Duration = Duration::from_millis(100);
/// US 配列の V。
const V: u16 = 9;

/// 使っている、添付できるアプリ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub pid: i32,
    pub place: Place,
}

/// `place` の部品を読み、キーを送ることを許されているか。尋ねるダイアログは出さない。
#[must_use]
pub fn is_allowed(place: Place) -> bool {
    // SAFETY: どちらも、許可の有無を聞くだけ。キーは macOS が持つ定数で、値はその求める型に合わせてある。
    unsafe {
        let Some(target) = target_key() else {
            return AXIsProcessTrusted();
        };
        let bundle = CFString::from_static_str(place.bundle());
        let options = CFDictionary::<CFString, CFString>::from_slices(&[target], &[&bundle]);
        AXIsProcessTrustedWithOptions(Some(options.as_opaque()))
    }
}

/// 許可をアプリごとに選ぶ macOS（27.3 以降）か。
///
/// 支援技術のほかのアプリは「アクセシビリティ」の一覧に載らず、頼んでもダイアログが出ない。利用者が
/// 「システムとアプリの保護の上書き」に足す。
#[must_use]
pub fn is_added_by_hand() -> bool {
    target_key().is_some()
}

/// 相手のアプリを指定するキー。前の macOS にはなく、直に使うと起動できないので、動かしてから探す。
fn target_key() -> Option<&'static CFString> {
    const NAME: &CStr = c"kAXTrustedCheckOptionTargetBundleIdentifier";
    // SAFETY: 見つかれば、macOS が持ち続ける `CFStringRef` の定数の場所を指す。
    unsafe {
        let found = libc::dlsym(libc::RTLD_DEFAULT, NAME.as_ptr());
        found
            .cast::<Option<&'static CFString>>()
            .as_ref()
            .copied()?
    }
}

/// macOS に許可を頼む。27.3 より前では、ダイアログが出て、システム設定の一覧にこのアプリが載る。
pub fn ask() {
    // SAFETY: キーは macOS が持つ定数で、値はその求める型に合わせてある。
    unsafe {
        let options = CFDictionary::<CFString, CFBoolean>::from_slices(
            &[kAXTrustedCheckOptionPrompt],
            &[CFBoolean::new(true)],
        );
        AXIsProcessTrustedWithOptions(Some(options.as_opaque()));
    }
}

/// 手前のアプリが、添付できるものならそれを返す。
#[must_use]
pub fn front() -> Option<Target> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    let place = Place::of(&app.bundleIdentifier()?.to_string())?;
    let pid = app.processIdentifier();
    Some(Target { pid, place })
}

/// フォーカスが、貼ってよい入力欄にあるか。相手の答えを待つので、画面のスレッドから呼ばない。
#[must_use]
pub fn takes(target: Target) -> bool {
    for left in (0..TRIES).rev() {
        let field = focused(target.pid).unwrap_or_default();
        if left == 0 || !field.is_vague() {
            return target.place.takes(&field);
        }
        thread::sleep(WAIT);
    }
    false
}

/// フォーカスのある部品。答えなければ `None`。
#[must_use]
pub fn focused(pid: i32) -> Option<Field> {
    let element = element(&application(pid), "AXFocusedUIElement")?;
    let mut classes = Vec::new();
    let mut next = Some(element.clone());
    for _ in 0..DEEPEST {
        let Some(now) = next else { break };
        classes.extend(names(&now));
        next = self::element(&now, "AXParent");
    }
    Some(Field {
        role: string(&element, "AXRole"),
        subrole: string(&element, "AXSubrole"),
        can_write: can_write(&element),
        classes,
    })
}

fn application(pid: i32) -> CFRetained<AXUIElement> {
    // SAFETY: 全体の部品に決めた秒数は、このプロセスが聞くすべての部品に効く。アプリの部品は、どの番号でも
    // 作れて、もう動いていなければ、聞いたときに失敗する。
    unsafe {
        AXUIElement::new_system_wide().set_messaging_timeout(LIMIT);
        AXUIElement::new_application(pid)
    }
}

fn read(element: &AXUIElement, name: &'static str) -> Option<CFRetained<CFType>> {
    let mut value: *const CFType = std::ptr::null();
    // SAFETY: `value` は、受け取る間ずっと有効な場所。
    let done = unsafe {
        element.copy_attribute_value(&CFString::from_static_str(name), NonNull::from(&mut value))
    };
    if done != AXError::Success {
        return None;
    }
    let value = NonNull::new(value.cast_mut())?;
    // SAFETY: 名前に Copy が付く関数が返した、自分が片付ける値。
    Some(unsafe { CFRetained::from_raw(value) })
}

fn element(from: &AXUIElement, name: &'static str) -> Option<CFRetained<AXUIElement>> {
    read(from, name)?.downcast().ok()
}

fn string(element: &AXUIElement, name: &'static str) -> String {
    let value = read(element, name).and_then(|value| value.downcast::<CFString>().ok());
    value.map(|value| value.to_string()).unwrap_or_default()
}

fn list(element: &AXUIElement, name: &'static str) -> Vec<CFRetained<CFType>> {
    let list = read(element, name).and_then(|value| value.downcast::<CFArray>().ok());
    let Some(list) = list else { return Vec::new() };
    // SAFETY: どの要素も CoreFoundation の値で、種類は取り出した側が確かめる。
    unsafe { list.cast_unchecked::<CFType>() }.iter().collect()
}

fn names(element: &AXUIElement) -> Vec<String> {
    list(element, "AXDOMClassList")
        .into_iter()
        .filter_map(|name| name.downcast::<CFString>().ok())
        .map(|name| name.to_string())
        .collect()
}

fn children(element: &AXUIElement) -> impl Iterator<Item = CFRetained<AXUIElement>> + use<> {
    list(element, "AXChildren")
        .into_iter()
        .filter_map(|child| child.downcast().ok())
}

fn can_write(element: &AXUIElement) -> bool {
    let mut can_write = 0;
    // SAFETY: `can_write` は、受け取る間ずっと有効な場所。値は読まない。
    let done = unsafe {
        element.is_attribute_settable(
            &CFString::from_static_str("AXValue"),
            NonNull::from(&mut can_write),
        )
    };
    done == AXError::Success && can_write != 0
}

/// 貼り付ける。途中で手前のアプリが替わっても、ほかのアプリには貼らない。
///
/// メニューの「ペースト」を実行する。T3 Code は、送った ⌘V が届いても貼らない。見つからなければ ⌘V を送る。
pub fn paste(pid: i32) {
    let done = paste_item(pid).map(|item| {
        // SAFETY: メニューの項目を選ぶだけ。もう無ければ失敗する。
        unsafe { item.perform_action(&CFString::from_static_str("AXPress")) }
    });
    // 答えが遅いだけなら、もう貼っていることがある。重ねて貼らない。
    if !matches!(done, Some(AXError::Success | AXError::CannotComplete)) {
        press_v(pid);
    }
}

/// メニューの「ペースト」。言葉はアプリの言語で変わるので、動きの名前で探す。
fn paste_item(pid: i32) -> Option<CFRetained<AXUIElement>> {
    let bar = element(&application(pid), "AXMenuBar")?;
    let mut items = children(&bar)
        .flat_map(|title| children(&title))
        .flat_map(|menu| children(&menu));
    items.find(|item| string(item, "AXIdentifier") == "paste:")
}

fn press_v(pid: i32) {
    let letter = [u16::from(b'v')];
    for is_down in [true, false] {
        let event = CGEvent::new_keyboard_event(None, V, is_down);
        let event = event.as_deref();
        // 利用者がまだ押しているキーを混ぜない。
        CGEvent::set_flags(event, CGEventFlags::MaskCommand);
        // SAFETY: 長さは、渡す文字の数と同じ。
        unsafe { CGEvent::keyboard_set_unicode_string(event, 1, letter.as_ptr()) };
        CGEvent::post_to_pid(pid, event);
    }
}
