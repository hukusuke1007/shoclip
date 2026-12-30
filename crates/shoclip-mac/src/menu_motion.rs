//! メニューバーのメニューを、アイコンから広がるように開き、アイコンへ縮むように閉じる。
//!
//! 動きと長さは ShoHerd（同じ作者のアプリ）に揃える。メニューは標準の `NSMenu` のままで、キーボードと
//! 読み上げの操作も変わらない。変えるのは窓の見せ方だけ。公開されていない機能を使うので、macOS に
//! なければ何もせず、標準どおりに開閉する。

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::{self, NonNull};
use std::rc::Rc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use block2::RcBlock;
use objc2::ffi::method_getTypeEncoding;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, Bool, Imp, Sel};
use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{
    NSEvent, NSMenu, NSMenuDidBeginTrackingNotification, NSMenuDidEndTrackingNotification,
    NSScreen, NSStatusItem, NSWindow, NSWorkspace,
};
use objc2_core_foundation::CGAffineTransform;
use objc2_foundation::{
    NSNotification, NSNotificationCenter, NSNotificationName, NSRunLoop, NSRunLoopCommonModes,
    NSString, NSTimer,
};

/// 開くときの長さ（秒）
const OPEN: f64 = 0.38;
/// 閉じるときの長さ（秒）。標準のメニューが薄れて消えるまでの時間に合わせる
const CLOSE: f64 = 0.23;
/// 開き始めと閉じ終わりの大きさ
const SMALL: f64 = 0.12;
const FRAMES_PER_SECOND: f64 = 120.0;

/// `item` のメニューに、アプリが終わるまで動きを付ける。ほかのメニューは変えない。
pub fn follow(item: Retained<NSStatusItem>, mtm: MainThreadMarker) {
    let motion = Motion::default();
    let is_open = Rc::new(Cell::new(false));
    // SAFETY: AppKit が定義している定数。
    let (began, ended) = unsafe {
        (
            NSMenuDidBeginTrackingNotification,
            NSMenuDidEndTrackingNotification,
        )
    };
    let (opening, opened) = (motion.clone(), is_open.clone());
    observe(began, move |notification| {
        let menu = notification.object().map(|menu| menu.downcast::<NSMenu>());
        // メニューは、開いている間だけアイコンに付く。
        if let (Some(Ok(menu)), Some(own)) = (menu, item.menu(mtm))
            && ptr::eq(&*menu, &*own)
        {
            opened.set(true);
            opening.open();
        }
    });
    // 次の2つは公開されていない知らせ。届かなくなっても、標準の開き方と閉じ方に戻るだけで済む。
    let appearing = motion.clone();
    let appears = NSString::from_str("_NSWindowWillBecomeVisible");
    observe(&appears, move |notification| {
        if let Some(Ok(window)) = notification.object().map(|window| window.downcast()) {
            appearing.appear(window, mtm);
        }
    });
    let closing = motion.clone();
    let ending = NSString::from_str("NSMenuWillEndTrackingNotification");
    observe(&ending, move |_| closing.close());
    observe(ended, move |_| {
        if is_open.replace(false) {
            motion.finish();
        }
    });
}

/// アプリの中の知らせを受ける。アプリが終わるまで続ける。
fn observe(name: &NSNotificationName, action: impl Fn(&NSNotification) + 'static) {
    let block = RcBlock::new(move |notification: NonNull<NSNotification>| {
        // SAFETY: 渡されるポインターは、呼び出しの間は有効。
        action(unsafe { notification.as_ref() });
    });
    // SAFETY: AppKit の知らせはメインスレッドで届く。ブロックは通知センターが持ち続ける。
    unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(name),
            None,
            None,
            &block,
        );
    }
}

#[derive(Default)]
struct State {
    /// 動かしている、または開いているメニューの窓
    stage: Option<Stage>,
    /// 開き始めたメニューの窓が現れるのを待っている
    waits: bool,
    timer: Option<Retained<NSTimer>>,
}

/// メインスレッドだけで使う。
#[derive(Clone, Default)]
struct Motion(Rc<RefCell<State>>);

impl Motion {
    /// メニューが開き始めた。窓はこの後に現れる。
    fn open(&self) {
        self.finish();
        let reduces = NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion();
        self.0.borrow_mut().waits = !reduces;
    }

    /// 窓が現れる直前に呼ぶ。後から動かすと、一瞬だけ元の大きさで見える。
    fn appear(&self, window: Retained<NSWindow>, mtm: MainThreadMarker) {
        let class = window.class();
        let is_menu = class.name().to_bytes().ends_with(b"NSPopupMenuWindow");
        if !is_menu || !std::mem::take(&mut self.0.borrow_mut().waits) {
            return;
        }
        fade_on_every_close(class);
        if let Some(stage) = Stage::new(window, mtm) {
            self.play(stage, true);
        }
    }

    /// メニューが閉じ始めた。標準の動きで薄れて消えるまでの間に、大きさを縮める。
    fn close(&self) {
        let stage = self.0.borrow_mut().stage.take();
        if let Some(stage) = stage {
            IS_CLOSING.store(true, Ordering::Relaxed);
            self.play(stage, false);
        }
    }

    /// メニューが閉じ終わった。同じ窓はほかのメニューにも使われるので、元の大きさに戻す。
    fn finish(&self) {
        IS_CLOSING.store(false, Ordering::Relaxed);
        self.stop();
        let stage = self.0.borrow_mut().stage.take();
        if let Some(mut stage) = stage {
            stage.resize(1.0);
        }
    }

    fn play(&self, mut stage: Stage, opens: bool) {
        self.stop();
        // 開いている途中で閉じても、その大きさから縮める。
        let first = stage.size;
        if opens {
            stage.fade_in(first);
            stage.resize(first);
        }
        self.0.borrow_mut().stage = Some(stage);
        let (motion, started) = (self.clone(), Instant::now());
        let frame = RcBlock::new(move |_: NonNull<NSTimer>| {
            // 終わりにタイマーを止めると、このブロックも片付けられる。先に写しを取る。
            let motion = motion.clone();
            let length = if opens { OPEN } else { CLOSE };
            let time = (started.elapsed().as_secs_f64() / length).min(1.0);
            if let Some(stage) = &mut motion.0.borrow_mut().stage {
                if opens {
                    stage.fade_in(opened(time));
                    stage.resize(opened(time));
                } else {
                    stage.resize(first * (1.0 - closed(time)));
                }
            }
            if time >= 1.0 {
                motion.stop();
            }
        });
        let every = 1.0 / FRAMES_PER_SECOND;
        // SAFETY: タイマーはメインの実行ループで動き、ブロックもそこだけで使う。
        unsafe {
            let timer = NSTimer::timerWithTimeInterval_repeats_block(every, true, &frame);
            // 既定のモードでは、メニューを開いている間は動かない。
            NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
            self.0.borrow_mut().timer = Some(timer);
        }
    }

    fn stop(&self) {
        let timer = self.0.borrow_mut().timer.take();
        if let Some(timer) = timer {
            timer.invalidate();
        }
    }
}

/// どこまで開いたか。勢いよく広がって、静かに止まる。
fn opened(time: f64) -> f64 {
    1.0 - (1.0 - time).powi(4)
}

/// どこまで閉じたか。静かに動き出して、縮む。
fn closed(time: f64) -> f64 {
    time.powi(2) * (3.0 - 2.0 * time)
}

/// 縮めている途中か。この間に閉じる窓は、いつも薄れて消えるようにする。
static IS_CLOSING: AtomicBool = AtomicBool::new(false);

/// 標準のメニューは、Esc などでは薄れて消えるが、外側を押すとすぐに消える。どちらでも同じ動きにする。
fn fade_on_every_close(class: &AnyClass) {
    type Close = unsafe extern "C-unwind" fn(&NSWindow, Sel, Bool, *const c_void);
    static ORIGINAL: OnceLock<Close> = OnceLock::new();
    unsafe extern "C-unwind" fn close(
        window: &NSWindow,
        selector: Sel,
        fades: Bool,
        done: *const c_void,
    ) {
        let fades = fades.as_bool() || IS_CLOSING.load(Ordering::Relaxed);
        if let Some(original) = ORIGINAL.get() {
            // SAFETY: 受け取った引数を、そのまま元のメソッドに渡す。
            unsafe { original(window, selector, Bool::new(fades), done) };
        }
    }

    // 公開されていないメソッドなので、形が変わっていたら触らない。外側を押すとすぐ消えるだけで済む。
    let Some(method) = class.instance_method(sel!(closeAnimated:completion:)) else {
        return;
    };
    // SAFETY: メソッドの型の表記は、NUL で終わる文字列。
    let types = unsafe { CStr::from_ptr(method_getTypeEncoding(method)) };
    if ORIGINAL.get().is_some() || !is_close(types) {
        return;
    }
    // SAFETY: 引数と戻り値の形は、上で確かめた。
    unsafe {
        let original = std::mem::transmute::<Imp, Close>(method.implementation());
        if ORIGINAL.set(original).is_ok() {
            method.set_implementation(std::mem::transmute::<Close, Imp>(close));
        }
    }
}

/// 真偽値とブロックを受け取り、何も返さないメソッドか。数字は引数の位置なので見ない。
fn is_close(types: &CStr) -> bool {
    let is_kind = |byte: &u8| !byte.is_ascii_digit();
    let kinds: Vec<_> = types.to_bytes().iter().copied().filter(is_kind).collect();
    [&b"v@:B@?"[..], b"v@:c@?"].contains(&&kinds[..])
}

type MainConnection = unsafe extern "C" fn() -> c_int;
type SetTransform = unsafe extern "C" fn(c_int, u32, CGAffineTransform) -> c_int;

/// 動かすメニューの窓と、広がる起点。座標は、最初の画面の左上から数える。
struct Stage {
    window: Retained<NSWindow>,
    from: (f64, f64),
    screen: f64,
    /// 0（アイコンの大きさ）から 1（元の大きさ）まで
    size: f64,
    set: SetTransform,
    connection: c_int,
}

impl Stage {
    fn new(window: Retained<NSWindow>, mtm: MainThreadMarker) -> Option<Self> {
        let main = find(c"CGSMainConnectionID")?;
        let set = find(c"CGSSetWindowTransform")?;
        // SAFETY: 名前から見つけた関数の型は、長く変わっていない。
        let (main, set) = unsafe {
            (
                std::mem::transmute::<*mut c_void, MainConnection>(main),
                std::mem::transmute::<*mut c_void, SetTransform>(set),
            )
        };
        let screen = NSScreen::screens(mtm).firstObject()?.frame().size.height;
        let (left, top) = corner(&window, screen);
        // 押したアイコンの位置から広げる。キーボードで開いたときは、左の端に近い所からにする。
        let mouse = NSEvent::mouseLocation().x;
        let is_over = (left..=left + window.frame().size.width).contains(&mouse);
        Some(Self {
            from: (if is_over { mouse } else { left + 20.0 }, top),
            screen,
            size: 0.0,
            set,
            // SAFETY: 引数のない関数。
            connection: unsafe { main() },
            window,
        })
    }

    fn fade_in(&self, size: f64) {
        self.window.setAlphaValue((size * 1.6).min(1.0));
    }

    fn resize(&mut self, size: f64) {
        self.size = size;
        self.scale(&self.window);
        // macOS 26 からは、背景と中身と影を子の窓が描いている。
        for child in self.window.childWindows().iter().flatten() {
            self.scale(&child);
        }
    }

    fn scale(&self, window: &NSWindow) {
        let Ok(number) = u32::try_from(window.windowNumber()) else {
            return;
        };
        let scale = SMALL + (1.0 - SMALL) * self.size;
        let transform = around(self.from, corner(window, self.screen), scale);
        // SAFETY: このアプリの窓だけを変える。失敗すれば元の大きさのままになる。
        unsafe { (self.set)(self.connection, number, transform) };
    }
}

/// `from` を動かさずに、左上が `corner` の窓を `scale` 倍で見せる変換。画面の点を、窓の中の点に移す。
fn around(from: (f64, f64), corner: (f64, f64), scale: f64) -> CGAffineTransform {
    CGAffineTransform {
        a: 1.0 / scale,
        b: 0.0,
        c: 0.0,
        d: 1.0 / scale,
        tx: from.0 - corner.0 - from.0 / scale,
        ty: from.1 - corner.1 - from.1 / scale,
    }
}

/// 窓の左上
fn corner(window: &NSWindow, screen: f64) -> (f64, f64) {
    let frame = window.frame();
    let top = screen - (frame.origin.y + frame.size.height);
    (frame.origin.x, top)
}

/// 読み込み済みのライブラリから、公開されていない関数を探す。
fn find(name: &CStr) -> Option<*mut c_void> {
    unsafe extern "C" {
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }
    /// すべてのライブラリから探す
    const RTLD_DEFAULT: *mut c_void = ptr::without_provenance_mut(-2_isize as usize);
    // SAFETY: 名前は NUL で終わる文字列。
    let found = unsafe { dlsym(RTLD_DEFAULT, name.as_ptr()) };
    (!found.is_null()).then_some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 画面の点が、窓の中のどこを映すか。
    fn seen(transform: CGAffineTransform, (x, y): (f64, f64)) -> (f64, f64) {
        (
            transform.a * x + transform.tx,
            transform.d * y + transform.ty,
        )
    }

    #[test]
    fn a_menu_opens_from_the_icon_to_its_full_size() {
        assert_eq!((opened(0.0), opened(1.0)), (0.0, 1.0));
        assert_eq!((closed(0.0), closed(1.0)), (0.0, 1.0));
        // 開くときは出だしが、閉じるときは終わりが速い。
        assert!(opened(0.25) > 0.6);
        assert!(closed(0.25) < 0.2);
    }

    #[test]
    fn the_clicked_point_stays_while_a_menu_grows() {
        let (from, corner) = ((1000.0, 24.0), (900.0, 24.0));
        for scale in [SMALL, 0.5, 1.0] {
            assert_eq!(seen(around(from, corner, scale), from), (100.0, 0.0));
        }
        // 半分の大きさでは、起点から 10 離れた所に、窓の 20 離れた所が見える。
        let half = around(from, corner, 0.5);
        assert_eq!(seen(half, (1010.0, 34.0)), (120.0, 20.0));
        // 元の大きさでは、窓がそのまま見える。
        let full = around(from, corner, 1.0);
        assert_eq!(seen(full, (950.0, 60.0)), (50.0, 36.0));
    }

    #[test]
    fn only_a_method_of_the_known_shape_is_replaced() {
        assert!(is_close(c"v28@0:8B16@?20"));
        assert!(is_close(c"v28@0:8c16@?20"));
        assert!(!is_close(c"v24@0:8@?16"));
        assert!(!is_close(c"@28@0:8B16@?20"));
    }
}
