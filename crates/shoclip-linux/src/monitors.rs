//! つながっているディスプレイ。
//!
//! 座標は、重ねて出す窓と同じ、GTK（X11）のもの。GNOME が使う座標とは、拡大率によって違う。

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use gtk::gdk::prelude::*;
use gtk::gdk::{self, Rectangle};
use gtk::gio::{self, BusType, DBusCallFlags};
use gtk::glib::{Variant, VariantTy};
use shoclip_core::geometry::Rect;

use crate::MainThreadMarker;
use crate::portal::{NONE, SOON, milliseconds};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Monitor {
    pub id: u32,
    /// すべての画面を通した位置
    pub place: Rect,
    /// 上のバーと Dock を除いた所
    pub area: Rect,
    /// 1ポイントのピクセル数
    pub scale: f64,
    /// GNOME での左上の位置。撮る映像と組にする
    pub logical: Option<(i32, i32)>,
}

/// 最後に見た一覧。主なディスプレイを先にする。GTK は画面のスレッドでしか使えないので、ほかのスレッドはこれを読む。
static LAST: Mutex<Vec<Monitor>> = Mutex::new(Vec::new());

fn last() -> MutexGuard<'static, Vec<Monitor>> {
    LAST.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn all() -> Vec<Monitor> {
    last().clone()
}

pub(crate) fn find(id: u32) -> Option<Monitor> {
    last().iter().find(|monitor| monitor.id == id).cloned()
}

/// つなぎ直したときに、一覧を新しくする。
pub(crate) fn watch(mtm: MainThreadMarker) {
    let _ = look(mtm);
    if let Some(screen) = gdk::Screen::default() {
        screen.connect_monitors_changed(move |_| drop(look(mtm)));
        screen.connect_size_changed(move |_| drop(look(mtm)));
    }
}

pub(crate) fn look(_: MainThreadMarker) -> Vec<Monitor> {
    let Some(display) = gdk::Display::default() else {
        return Vec::new();
    };
    let known = known();
    let count = display.n_monitors();
    let mut found: Vec<(bool, Monitor)> = (0..count)
        .filter_map(|at| display.monitor(at))
        .zip(1..)
        .map(|(monitor, at)| {
            let name = monitor.model().map(String::from);
            let name = name.unwrap_or_else(|| format!("#{at}"));
            let place = rect(monitor.geometry());
            let known = known.get(&name);
            let of_gtk = f64::from(monitor.scale_factor());
            let scale = known.map_or(of_gtk, |known| f64::from(known.width) / place.width);
            let found = Monitor {
                id: number(&name),
                place,
                area: rect(monitor.workarea()),
                scale,
                logical: known.map(|known| known.position),
            };
            (monitor.is_primary(), found)
        })
        .collect();
    found.sort_by_key(|(is_primary, _)| !is_primary);
    let found: Vec<_> = found.into_iter().map(|(_, monitor)| monitor).collect();
    last().clone_from(&found);
    found
}

fn rect(from: Rectangle) -> Rect {
    let [x, y, width, height] = [from.x(), from.y(), from.width(), from.height()].map(f64::from);
    Rect::new(x, y, width, height)
}

/// つなぎ口の名前ごとに決めた番号。抜いてつなぎ直しても、動いている間は変わらない。
fn number(name: &str) -> u32 {
    static NUMBERS: Mutex<Vec<String>> = Mutex::new(Vec::new());
    let mut numbers = NUMBERS.lock().unwrap_or_else(PoisonError::into_inner);
    let at = numbers.iter().position(|one| one == name);
    let at = at.unwrap_or_else(|| {
        numbers.push(name.to_owned());
        numbers.len() - 1
    });
    u32::try_from(at + 1).unwrap_or(u32::MAX)
}

/// GNOME が教える、ディスプレイの様子。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Known {
    position: (i32, i32),
    /// 縦置きなら、縦横を入れ替えた後の幅（ピクセル）
    width: i32,
}

/// GNOME でなければ、空になる。
fn known() -> HashMap<String, Known> {
    const DISPLAY: &str = "org.gnome.Mutter.DisplayConfig";
    let state = gio::bus_get_sync(BusType::Session, NONE).and_then(|bus| {
        bus.call_sync(
            Some(DISPLAY),
            "/org/gnome/Mutter/DisplayConfig",
            DISPLAY,
            "GetCurrentState",
            None,
            None::<&VariantTy>,
            DBusCallFlags::NONE,
            milliseconds(SOON),
            NONE,
        )
    });
    state.map(|state| read(&state)).unwrap_or_default()
}

/// 答えの形は `(u a((ssss)a(siiddada{sv})a{sv}) a(iiduba(ssss)a{sv}) a{sv})`。
fn read(state: &Variant) -> HashMap<String, Known> {
    let mut sizes = HashMap::new();
    for monitor in state.child_value(1).iter() {
        let name: Option<String> = monitor.child_value(0).child_value(0).get();
        let is_now = |mode: &Variant| {
            let more = gtk::glib::VariantDict::new(Some(&mode.child_value(6)));
            more.lookup::<bool>("is-current").ok().flatten() == Some(true)
        };
        let mode = monitor.child_value(1).iter().find(is_now);
        let size = mode.and_then(|mode| {
            Some((
                mode.child_value(1).get::<i32>()?,
                mode.child_value(2).get()?,
            ))
        });
        if let (Some(name), Some(size)) = (name, size) {
            sizes.insert(name, size);
        }
    }
    let mut known = HashMap::new();
    for place in state.child_value(2).iter() {
        let position = (place.child_value(0).get(), place.child_value(1).get());
        let (Some(x), Some(y)) = position else {
            continue;
        };
        // 1 と 3 が 90 度と 270 度、5 と 7 がその裏返し。
        let is_turned = place.child_value(3).get::<u32>().unwrap_or(0) % 2 == 1;
        // 同じ画面を映していれば、いくつかある。
        for monitor in place.child_value(5).iter() {
            let name: Option<String> = monitor.child_value(0).get();
            if let Some(name) = name
                && let Some((width, height)) = sizes.get(&name)
            {
                let width = if is_turned { *height } else { *width };
                let position = (x, y);
                known.insert(name, Known { position, width });
            }
        }
    }
    known
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answer_of_gnome_is_read() {
        let kind = "(ua((ssss)a(siiddada{sv})a{sv})a(iiduba(ssss)a{sv})a{sv})";
        let text = "(1, [(('DP-1', 'v', 'p', 's'), \
            [('a', 1920, 1080, 60.0, 1.0, [1.0], {}), \
             ('b', 3840, 2160, 60.0, 2.0, [2.0], {'is-current': <true>})], {}), \
            (('HDMI-1', 'v', 'p', 's'), \
            [('c', 1920, 1200, 60.0, 1.0, [1.0], {'is-current': <true>})], {})], \
            [(0, 0, 2.0, 0, true, [('DP-1', 'v', 'p', 's')], {}), \
             (1920, 0, 1.0, 1, false, [('HDMI-1', 'v', 'p', 's')], {})], {})";
        let state = Variant::parse(Some(VariantTy::new(kind).unwrap()), text).unwrap();
        let known = read(&state);
        let expected = |position, width| Known { position, width };
        assert_eq!(known["DP-1"], expected((0, 0), 3840));
        // 縦置きなので、高さが幅になる。
        assert_eq!(known["HDMI-1"], expected((1920, 0), 1200));
    }

    #[test]
    fn a_connector_keeps_its_number() {
        let first = number("test-A");
        let second = number("test-B");
        assert_ne!(first, second);
        assert_eq!(number("test-A"), first);
    }
}
