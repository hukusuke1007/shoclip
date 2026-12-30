//! マウスを載せたときのカーソル。
//!
//! ShoClip は手前のアプリにならないので、macOS は、そのままではカーソルの変更を無視する。変えられるようにする公開の
//! 方法はない。ウインドウサーバーの設定（`SetsCursorInBackground`）を、あるときだけ使う。

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_int, c_void};
use std::sync::Once;
use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2_app_kit::NSCursor;
use objc2_core_foundation::{CFBoolean, CFRetained, CFString};

/// これより長く止まっていたマウスが動いたら、載ったばかりとみなす。
const REST: Duration = Duration::from_millis(150);

/// 部品に載っているマウスが、最後に動いた時刻。
#[derive(Default)]
pub(super) struct Pointed(Cell<Option<Instant>>);

impl Pointed {
    /// マウスが動いた。載ったばかりか、しばらく止まっていたなら `true` を返す。
    pub fn touch(&self) -> bool {
        let last = self.0.replace(Some(Instant::now()));
        last.is_none_or(|at| at.elapsed() > REST)
    }

    pub fn leave(&self) {
        self.0.set(None);
    }

    /// 載っていれば、最後に動いてからの長さ。
    pub fn since(&self) -> Option<Duration> {
        Some(self.0.get()?.elapsed())
    }
}

/// 今のカーソルを確かめる間隔。確かめるには絵を読むので、動くたびにはしない。
const LOOK: Duration = Duration::from_millis(80);

thread_local! {
    /// このアプリが出しているカーソル
    static SHOWN: RefCell<Option<Retained<NSCursor>>> = const { RefCell::new(None) };
    static LOOKED: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// マウスが動くたびに呼んでよい。
pub(super) fn show(cursor: &Retained<NSCursor>) {
    let is_new = SHOWN.with_borrow(|shown| shown.as_ref() != Some(cursor));
    if !is_new && LOOKED.get().is_some_and(|at| at.elapsed() < LOOK) {
        return;
    }
    LOOKED.set(Some(Instant::now()));
    // 下のアプリが、後から自分のカーソルに戻すことがある。続けて同じものを出すと、AppKit が省く。
    if !is_new && !is_now(cursor) {
        NSCursor::arrowCursor().set();
    }
    cursor.set();
    SHOWN.set(Some(cursor.clone()));
}

/// 出していれば、矢印に戻す。下のアプリがもう変えていれば、そのままにする。
pub(super) fn reset() {
    if SHOWN.take().is_some_and(|shown| is_now(&shown)) {
        NSCursor::arrowCursor().set();
    }
}

fn is_now(cursor: &NSCursor) -> bool {
    #[allow(deprecated)]
    NSCursor::currentSystemCursor().is_none_or(|now| {
        now.hotSpot() == cursor.hotSpot() && now.image().size() == cursor.image().size()
    })
}

/// 手前のアプリでなくても、カーソルを変えられるようにする。初めてカーソルを変える前に呼ぶ。
pub(super) fn allow() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        type Connection = extern "C" fn() -> c_int;
        type Set = extern "C" fn(c_int, c_int, *const CFString, *const CFBoolean) -> c_int;
        unsafe extern "C" {
            fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
        }
        // 読み込んであるものの、すべてから探す（`RTLD_DEFAULT`）。
        let everywhere = std::ptr::without_provenance_mut(usize::MAX - 1);
        // SAFETY: 名前は終端のある文字列で、なければ null が返る。
        let find = |name: &CStr| unsafe { dlsym(everywhere, name.as_ptr()) };
        let connection = find(c"CGSMainConnectionID");
        let set = find(c"CGSSetConnectionProperty");
        if connection.is_null() || set.is_null() {
            return;
        }
        let key = CFString::from_static_str("SetsCursorInBackground");
        // SAFETY: どちらも null でなく、macOS 27 まで、この形で呼べている。
        unsafe {
            let connection = std::mem::transmute::<*mut c_void, Connection>(connection)();
            let set = std::mem::transmute::<*mut c_void, Set>(set);
            set(
                connection,
                connection,
                CFRetained::as_ptr(&key).as_ptr(),
                CFBoolean::new(true),
            );
        }
    });
}
