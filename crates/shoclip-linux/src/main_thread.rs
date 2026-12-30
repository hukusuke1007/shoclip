//! 画面のスレッド。GTK の部品は、ここでしか使えない。

use std::marker::PhantomData;
use std::time::Duration;

use gtk::glib;

/// 画面のスレッドにいることの印。
#[derive(Debug, Clone, Copy)]
pub struct MainThreadMarker(PhantomData<*const ()>);

impl MainThreadMarker {
    #[must_use]
    pub fn new() -> Option<Self> {
        gtk::is_initialized_main_thread().then_some(Self(PhantomData))
    }
}

/// いつも後で動かす。
pub fn post(work: impl FnOnce() + Send + 'static) {
    glib::idle_add_once(work);
}

pub fn after(wait: Duration, work: impl FnOnce() + Send + 'static) {
    glib::timeout_add_once(wait, work);
}
