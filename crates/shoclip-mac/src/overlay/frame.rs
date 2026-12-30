use std::rc::Rc;

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSPopUpMenuWindowLevel;
use shoclip_core::geometry::Rect;

use super::grip::{Grip, Moves};
use super::hud::Press;
use super::parts::{Boxed, Color, Panel, rect};
use super::screen::Screen;

/// 枠と範囲の間。範囲の端にある文字と枠が重ならない。
const GAP: f64 = 1.0;
const LINE: f64 = 3.0;

/// 範囲の端から外へ、つかめる幅。
const REACH: f64 = 10.0;

/// 録画中の赤い枠。つかむと範囲を動かせる。録画には映らない。片付けると消える。
pub struct Frame {
    line: Retained<Panel>,
    /// 上、下、左、右の、つかめる所。見えない窓を枠に重ねる。
    ///
    /// 1枚で範囲ごと覆うと、範囲の中のアプリを操作できない。
    edges: [Retained<Panel>; 4],
}

impl Frame {
    #[must_use]
    pub fn show(
        screen: &Screen,
        region: Rect,
        press: &Rc<dyn Fn(Press)>,
        mtm: MainThreadMarker,
    ) -> Self {
        let new = || {
            let place = rect(Rect::new(0.0, 0.0, 0.0, 0.0));
            Panel::new(place, NSPopUpMenuWindowLevel, false, mtm)
        };
        let line = new();
        line.setIgnoresMouseEvents(true);
        let border = Boxed::new(Rect::new(0.0, 0.0, 0.0, 0.0), mtm);
        border.setWantsLayer(true);
        if let Some(layer) = border.layer() {
            layer.setBorderColor(Some(&Color::FRAME.ns().CGColor()));
            layer.setBorderWidth(LINE);
            layer.setCornerRadius(LINE + GAP);
        }
        line.setContentView(Some(&border));
        let edges = [(); 4].map(|()| {
            let edge = new();
            edge.catch_mouse();
            let grip = Grip::new(
                Rect::new(0.0, 0.0, 0.0, 0.0),
                Moves::Region(press.clone()),
                mtm,
            );
            edge.setContentView(Some(&grip));
            edge
        });
        let frame = Self { line, edges };
        frame.move_to(screen, region);
        frame.line.orderFrontRegardless();
        for edge in &frame.edges {
            edge.orderFrontRegardless();
        }
        frame
    }

    pub fn move_to(&self, screen: &Screen, region: Rect) {
        let place = |panel: &Panel, at: Rect| panel.setFrame_display(screen.place(at), true);
        place(&self.line, around(region, GAP + LINE, screen.whole()));
        for (edge, at) in self.edges.iter().zip(edges(region, screen.whole())) {
            place(edge, at);
        }
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        self.line.orderOut(None);
        for edge in &self.edges {
            edge.orderOut(None);
        }
    }
}

/// つかめる所。上、下、左、右の順で、重ならない。
fn edges(region: Rect, screen: Rect) -> [Rect; 4] {
    let outer = around(region, REACH, screen);
    let line = around(region, GAP + LINE, screen);
    // 画面の端では、枠が範囲の内側に入る。
    let (left, top) = (line.x + LINE, line.y + LINE);
    let (right, bottom) = (line.right() - LINE, line.bottom() - LINE);
    let tall = bottom - top;
    [
        Rect::new(outer.x, outer.y, outer.width, top - outer.y),
        Rect::new(outer.x, bottom, outer.width, outer.bottom() - bottom),
        Rect::new(outer.x, top, left - outer.x, tall),
        Rect::new(right, top, outer.right() - right, tall),
    ]
}

/// 範囲を `out` だけ外へ広げる。画面の端では、見えるように内側へ寄せる。
fn around(region: Rect, out: f64, screen: Rect) -> Rect {
    let (left, top) = ((region.x - out).max(0.0), (region.y - out).max(0.0));
    let right = (region.right() + out).min(screen.right());
    let bottom = (region.bottom() + out).min(screen.bottom());
    Rect::new(left, top, right - left, bottom - top)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect::new(0.0, 0.0, 1440.0, 900.0);

    #[test]
    fn the_line_is_outside_the_region() {
        let frame = around(Rect::new(100.0, 200.0, 300.0, 150.0), GAP + LINE, SCREEN);

        assert_eq!(frame, Rect::new(96.0, 196.0, 308.0, 158.0));
    }

    #[test]
    fn the_line_stays_on_the_display() {
        assert_eq!(around(SCREEN, GAP + LINE, SCREEN), SCREEN);
    }

    /// 範囲の中に重なると、下にあるアプリを操作できない。
    #[test]
    fn only_the_outside_can_be_grabbed() {
        let region = Rect::new(100.0, 200.0, 300.0, 150.0);

        assert_eq!(
            edges(region, SCREEN),
            [
                Rect::new(90.0, 190.0, 320.0, 9.0),
                Rect::new(90.0, 351.0, 320.0, 9.0),
                Rect::new(90.0, 199.0, 9.0, 152.0),
                Rect::new(401.0, 199.0, 9.0, 152.0),
            ]
        );
    }

    #[test]
    fn the_whole_display_can_still_be_grabbed_by_the_line() {
        assert!(
            edges(SCREEN, SCREEN)
                .iter()
                .all(|edge| edge.width >= LINE && edge.height >= LINE)
        );
    }
}
