//! 窓に載せたマウスの動き。

use std::cell::Cell;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant};

use gtk::glib;
use shoclip_core::geometry::Point;

use super::hud::Press;

/// これより長く止まっていたマウスが動いたら、動かし始めたとみなす。
const REST: Duration = Duration::from_millis(150);
/// これより動かしたら、使うつもりで動かしたとみなす。
pub(super) const SLIP: f64 = 3.0;
/// 載せて、これだけ止めたら、置いたとみなす。
const DWELL: Duration = Duration::from_millis(400);

#[derive(Default)]
pub(super) struct Pointed {
    /// 続けて動いているマウスの、動き始めの位置と、最後に知らされた時刻
    stroke: Cell<Option<(Point, Instant)>>,
    /// 利用者が最後に動かした時刻
    moved: Cell<Option<Instant>>,
    is_put: Cell<bool>,
    is_waiting: Cell<bool>,
}

impl Pointed {
    /// マウスが `now` にあると知らされた。動かし始めたら `true` を返す。止まっているマウスの下に窓が出ただけでも
    /// 知らされるので、離れた長さで見分ける。
    pub fn touch(&self, now: Point) -> bool {
        let going = self.stroke.get().filter(|(_, last)| last.elapsed() < REST);
        let from = going.map_or(now, |(from, _)| from);
        self.stroke.set(Some((from, Instant::now())));
        if (now.x - from.x).hypot(now.y - from.y) <= SLIP {
            return false;
        }
        let last = self.moved.replace(Some(Instant::now()));
        last.is_none_or(|at| at.elapsed() > REST)
    }

    pub fn leave(&self) {
        self.moved.set(None);
        self.is_put.set(false);
    }

    /// 載せて動かしていれば、最後に動かしてからの長さ。
    pub fn since(&self) -> Option<Duration> {
        Some(self.moved.get()?.elapsed())
    }

    /// 載せたまま置いていれば、最後に動かしてからの長さ。通り過ぎただけや、載せてすぐ押すときは `None`。
    pub fn since_put(&self) -> Option<Duration> {
        self.since().filter(|_| self.is_put.get())
    }

    /// 置いたら、`tell` で知らせる。
    pub fn wait(self: &Rc<Self>, tell: &Rc<dyn Fn(Press)>) {
        if !self.is_put.get() && !self.is_waiting.replace(true) {
            look(Rc::downgrade(self), tell.clone(), DWELL);
        }
    }
}

fn look(pointed: Weak<Pointed>, tell: Rc<dyn Fn(Press)>, wait: Duration) {
    glib::timeout_add_local_once(wait, move || {
        let Some(own) = pointed.upgrade() else { return };
        match own.since() {
            Some(since) if since < DWELL => look(pointed, tell, DWELL.saturating_sub(since)),
            since => {
                own.is_waiting.set(false);
                if since.is_some() {
                    own.is_put.set(true);
                    tell(Press::Over);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn at(x: f64) -> Point {
        Point { x, y: 0.0 }
    }

    #[test]
    fn a_window_that_appears_under_the_pointer_is_not_pointed_at() {
        let pointed = Pointed::default();
        assert!(!pointed.touch(at(10.0)));
        assert!(!pointed.touch(at(11.0)));
        assert_eq!(pointed.since(), None);
        assert!(pointed.touch(at(20.0)));
        assert!(!pointed.touch(at(30.0)));
        assert!(pointed.since().is_some());
        assert_eq!(pointed.since_put(), None);
        pointed.leave();
        assert_eq!(pointed.since(), None);
    }
}
