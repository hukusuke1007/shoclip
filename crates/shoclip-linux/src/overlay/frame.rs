//! 録画中の赤い枠。つかむと範囲の大きさを変えられる。
//!
//! 録画に映るので、範囲の外だけに出す。画面の端に付いた辺には、枠がない。

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gtk::gdk::EventMotion;
use gtk::glib::Propagation;
use gtk::prelude::*;
use shoclip_core::geometry::{Point, Rect, Side};

use super::hud::Press;
use super::pane::{Pane, arrow_for};
use super::pen::{Color, grown};
use super::pointed::Pointed;
use super::screen::{Screen, moved};
use crate::MainThreadMarker;

/// 枠と範囲の間。拡大率に端数があっても、枠が動画に入らない。
const GAP: f64 = 2.0;
const LINE: f64 = 2.0;

/// 範囲の端から外へ、つかめる幅。
const REACH: f64 = 10.0;
/// 角から、縦と横の両方をつかめる長さ。
const CORNER: f64 = 20.0;

/// 片付けると消える。
pub struct Frame {
    /// 上、下、左、右。1枚で範囲ごと覆うと、範囲の中のアプリを操作できない
    edges: [Rc<Pane>; 4],
    state: Rc<State>,
}

#[derive(Default)]
struct State {
    /// 撮影範囲（すべての画面を通した位置）
    region: Cell<Option<Rect>>,
    /// 枠の線
    line: Cell<Option<Rect>>,
    places: Cell<[Option<Rect>; 4]>,
    /// つかんだ所と端
    held: Cell<Option<(Point, Side)>>,
    pointed: Rc<Pointed>,
    is_aside: Cell<bool>,
}

impl Frame {
    #[must_use]
    pub fn show(
        screen: &Screen,
        region: Rect,
        press: &Rc<dyn Fn(Press)>,
        _: MainThreadMarker,
    ) -> Self {
        let state: Rc<State> = Rc::default();
        let edges = [0, 1, 2, 3].map(|at| {
            let pane = Rc::new(Pane::new(Rect::new(0.0, 0.0, 1.0, 1.0)));
            let shown = state.clone();
            pane.paint(move |pen| {
                if let (Some(line), Some(place)) = (shown.line.get(), shown.places.get()[at]) {
                    let line = moved(line, -place.x, -place.y);
                    pen.edge(line, LINE + GAP, (Color::FRAME, 1.0), LINE);
                }
            });
            listen(&pane, &state, press);
            pane
        });
        let frame = Self { edges, state };
        frame.move_to(screen, region);
        frame
    }

    /// マウスを枠に載せて止めていれば、最後に動いてからの長さ。枠の中は含まない。
    #[must_use]
    pub fn since_pointed(&self) -> Option<Duration> {
        let is_held = self.state.held.get().is_some();
        self.state.pointed.since_put().filter(|_| !is_held)
    }

    pub fn move_to(&self, screen: &Screen, region: Rect) {
        self.state.region.set(Some(screen.place(region)));
        let line = grown(region, GAP + LINE);
        self.state.line.set(Some(screen.place(line)));
        let places = edges(region, screen.whole()).map(|edge| screen.place(edge));
        self.state.places.set(places.map(Some));
        for (edge, place) in self.edges.iter().zip(places) {
            if place.width >= 1.0 && place.height >= 1.0 {
                edge.put(place);
                edge.0.queue_draw();
            }
        }
        self.show_or_hide();
    }

    /// 画像に映らないように、撮る間だけ隠す。
    pub fn step_aside(&self, is_aside: bool) {
        if self.state.is_aside.replace(is_aside) != is_aside {
            self.show_or_hide();
        }
    }

    fn show_or_hide(&self) {
        let places = self.state.places.get();
        for (edge, place) in self.edges.iter().zip(places) {
            let has_line = place.is_some_and(|one| one.width >= 1.0 && one.height >= 1.0);
            edge.0.set_visible(has_line && !self.state.is_aside.get());
        }
    }
}

fn listen(pane: &Rc<Pane>, state: &Rc<State>, press: &Rc<dyn Fn(Press)>) {
    let window = &pane.0;
    let at = |(x, y): (f64, f64)| Point { x, y };
    let side = |state: &State, at: Point| {
        let region = state.region.get().unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0));
        Side::at(region, at, CORNER)
    };
    let (of, tell, shown) = (state.clone(), press.clone(), Rc::downgrade(pane));
    window.connect_motion_notify_event(move |_, event: &EventMotion| {
        let now = at(event.root());
        if of.pointed.touch(now) {
            tell(Press::Over);
            of.pointed.wait(&tell);
        }
        if let Some((from, side)) = of.held.get() {
            let by = Point {
                x: now.x - from.x,
                y: now.y - from.y,
            };
            tell(Press::Stretch(side, by));
        } else if let Some(pane) = shown.upgrade() {
            pane.point(Some(arrow_for(side(&of, now))));
        }
        Propagation::Stop
    });
    let (of, tell) = (state.clone(), press.clone());
    window.connect_button_press_event(move |_, event| {
        let from = at(event.root());
        of.held.set(Some((from, side(&of, from))));
        tell(Press::Grab);
        Propagation::Stop
    });
    let (of, tell) = (state.clone(), press.clone());
    window.connect_button_release_event(move |_, _| {
        if of.held.take().is_some() {
            // 動かした後も載っているので、また載せ直すまで数えない。
            of.pointed.leave();
            tell(Press::Release);
        }
        Propagation::Stop
    });
    let (of, tell) = (state.clone(), press.clone());
    window.connect_leave_notify_event(move |_, _| {
        if of.held.get().is_none() {
            of.pointed.leave();
            tell(Press::Over);
        }
        Propagation::Stop
    });
}

/// 範囲の外側の、つかめる所。上、下、左、右の順で、重ならない。画面の外には出ない。
fn edges(region: Rect, screen: Rect) -> [Rect; 4] {
    let outer = on(grown(region, REACH), screen);
    let inner = on(grown(region, GAP), screen);
    [
        Rect::new(outer.x, outer.y, outer.width, inner.y - outer.y),
        Rect::new(
            outer.x,
            inner.bottom(),
            outer.width,
            outer.bottom() - inner.bottom(),
        ),
        Rect::new(outer.x, inner.y, inner.x - outer.x, inner.height),
        Rect::new(
            inner.right(),
            inner.y,
            outer.right() - inner.right(),
            inner.height,
        ),
    ]
}

/// `area` のうち、画面にある所。
fn on(area: Rect, screen: Rect) -> Rect {
    let (left, top) = (area.x.max(screen.x), area.y.max(screen.y));
    let right = area.right().min(screen.right());
    let bottom = area.bottom().min(screen.bottom());
    Rect::new(left, top, right - left, bottom - top)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect::new(0.0, 0.0, 1440.0, 900.0);

    /// 重なると、下にあるアプリを操作できず、枠も動画に映る。
    #[test]
    fn the_frame_stays_outside_the_region() {
        let region = Rect::new(100.0, 200.0, 300.0, 150.0);
        assert_eq!(
            edges(region, SCREEN),
            [
                Rect::new(90.0, 190.0, 320.0, 8.0),
                Rect::new(90.0, 352.0, 320.0, 8.0),
                Rect::new(90.0, 198.0, 8.0, 154.0),
                Rect::new(402.0, 198.0, 8.0, 154.0),
            ]
        );
    }

    #[test]
    fn a_side_on_the_edge_of_the_display_has_no_frame() {
        let area = |edge: Rect| edge.width * edge.height;
        assert_eq!(edges(SCREEN, SCREEN).map(area), [0.0; 4]);
        let corner = Rect::new(0.0, 0.0, 300.0, 200.0);
        let [top, bottom, left, right] = edges(corner, SCREEN).map(area);
        assert_eq!((top, left), (0.0, 0.0));
        assert!(bottom > 0.0 && right > 0.0);
    }
}
