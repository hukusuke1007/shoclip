use std::cell::Cell;
use std::ptr::NonNull;
use std::rc::Rc;
use std::time::Duration;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSCursor, NSEvent, NSEventModifierFlags, NSPopUpMenuWindowLevel};
use objc2_core_foundation::{CGPoint, CGRect};
use objc2_foundation::{NSRunLoop, NSRunLoopCommonModes, NSTimer};
use shoclip_core::geometry::Rect;

use super::cursor::{self, Pointed};
use super::edge::Edge;
use super::grip::{Grip, Moves};
use super::hud::Press;
use super::parts::{Boxed, Color, Panel, rect};
use super::screen::Screen;

/// 枠と範囲の間。範囲の端にある文字と枠が重ならない。
const GAP: f64 = 1.0;
const LINE: f64 = 2.0;

/// 範囲の端から外へ、つかめる幅。
const REACH: f64 = 10.0;

/// ⌘ を押しているかを見る間隔（秒）。キーの知らせを受け取るには、別の許可が要る。
const LOOK: f64 = 0.05;

/// 録画中の赤い枠。つかむと範囲の大きさを変えられる。録画には映らない。片付けると消える。
pub struct Frame {
    line: Retained<Panel>,
    /// 上、下、左、右の、つかめる所。見えない窓を枠に重ねる。
    ///
    /// 1枚で範囲ごと覆うと、範囲の中のアプリを操作できない。
    edges: [Retained<Panel>; 4],
    /// 範囲の中の、つかめる所。⌘ を押している間だけマウスを受け取り、ふだんは下のアプリに通す。
    inside: Retained<Panel>,
    watch: Retained<NSTimer>,
    /// 撮影範囲（macOS の座標）
    region: Rc<Cell<CGRect>>,
    pointed: Rc<Pointed>,
}

impl Frame {
    #[must_use]
    pub fn show(
        screen: &Screen,
        region: Rect,
        press: &Rc<dyn Fn(Press)>,
        mtm: MainThreadMarker,
    ) -> Self {
        let new = |level: isize| {
            let place = rect(Rect::new(0.0, 0.0, 0.0, 0.0));
            Panel::new(place, level, false, mtm)
        };
        let place = Rc::new(Cell::new(screen.place(region)));
        let line = new(NSPopUpMenuWindowLevel);
        line.setIgnoresMouseEvents(true);
        let border = Boxed::new(Rect::new(0.0, 0.0, 0.0, 0.0), mtm);
        border.setWantsLayer(true);
        if let Some(layer) = border.layer() {
            layer.setBorderColor(Some(&Color::FRAME.ns().CGColor()));
            layer.setBorderWidth(LINE);
            layer.setCornerRadius(LINE + GAP);
        }
        line.setContentView(Some(&border));
        let pointed = Rc::new(Pointed::default());
        let edges = [(); 4].map(|()| {
            let edge = new(NSPopUpMenuWindowLevel);
            edge.catch_mouse();
            let view = Edge::new(place.clone(), pointed.clone(), press.clone(), mtm);
            edge.setContentView(Some(&view));
            edge
        });
        // 停止ボタンが範囲の中にあっても押せるように、その下に置く。
        let inside = new(NSPopUpMenuWindowLevel - 1);
        inside.setIgnoresMouseEvents(true);
        let nowhere = Rect::new(0.0, 0.0, 0.0, 0.0);
        let hold = Grip::new(nowhere, Moves::Region(press.clone()), mtm);
        inside.setContentView(Some(&hold));
        hold.watch(None);
        let watch = watch(inside.clone(), hold);
        let frame = Self {
            line,
            edges,
            inside,
            watch,
            region: place,
            pointed,
        };
        frame.move_to(screen, region);
        frame.inside.orderFrontRegardless();
        frame.line.orderFrontRegardless();
        for edge in &frame.edges {
            edge.orderFrontRegardless();
        }
        frame
    }

    /// マウスが枠に載っていれば、最後に動いてからの長さ。枠の中は含まない。
    #[must_use]
    pub fn since_pointed(&self) -> Option<Duration> {
        let at = NSEvent::mouseLocation();
        let has_mouse = self.edges.iter().any(|edge| holds(edge.frame(), at));
        self.pointed.since().filter(|_| has_mouse)
    }

    pub fn move_to(&self, screen: &Screen, region: Rect) {
        let place = |panel: &Panel, at: Rect| panel.setFrame_display(screen.place(at), true);
        place(&self.line, around(region, GAP + LINE, screen.whole()));
        for (edge, at) in self.edges.iter().zip(edges(region, screen.whole())) {
            place(edge, at);
        }
        place(&self.inside, region);
        self.region.set(screen.place(region));
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        self.watch.invalidate();
        cursor::reset();
        self.inside.orderOut(None);
        self.line.orderOut(None);
        for edge in &self.edges {
            edge.orderOut(None);
        }
    }
}

/// ⌘ を押している間だけ、`inside` でマウスを受け取る。
fn watch(inside: Retained<Panel>, hold: Retained<Grip>) -> Retained<NSTimer> {
    let is_catching = Cell::new(false);
    let look = RcBlock::new(move |_: NonNull<NSTimer>| {
        let catches = catches(NSEvent::modifierFlags_class(), hold.is_held());
        if catches == is_catching.replace(catches) {
            return;
        }
        if catches {
            inside.catch_mouse();
        } else {
            inside.setIgnoresMouseEvents(true);
        }
        // マウスを動かさずに ⌘ を押したときは、入った知らせが届かない。
        if holds(inside.frame(), NSEvent::mouseLocation()) {
            if catches {
                cursor::show(&NSCursor::openHandCursor());
            } else {
                cursor::reset();
            }
        }
    });
    // SAFETY: メインスレッドの処理の輪に載せるので、`look` もメインスレッドで動く。
    unsafe {
        let timer = NSTimer::timerWithTimeInterval_repeats_block(LOOK, true, &look);
        NSRunLoop::currentRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes);
        timer
    }
}

fn holds(area: CGRect, at: CGPoint) -> bool {
    let (x, y) = (at.x - area.origin.x, at.y - area.origin.y);
    (0.0..area.size.width).contains(&x) && (0.0..area.size.height).contains(&y)
}

/// ほかの修飾キーも押していれば、ショートカットの途中とみなす。動かしている間は、⌘ を離しても続ける。
fn catches(keys: NSEventModifierFlags, is_held: bool) -> bool {
    let all = NSEventModifierFlags::Command
        | NSEventModifierFlags::Shift
        | NSEventModifierFlags::Option
        | NSEventModifierFlags::Control;
    is_held || keys & all == NSEventModifierFlags::Command
}

/// 枠の外側の、つかめる所。上、下、左、右の順で、重ならない。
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

        assert_eq!(frame, Rect::new(97.0, 197.0, 306.0, 156.0));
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
    fn the_inside_is_grabbed_only_with_command() {
        let command = NSEventModifierFlags::Command;

        assert!(!catches(NSEventModifierFlags::empty(), false));
        assert!(catches(command, false));
        assert!(catches(command | NSEventModifierFlags::CapsLock, false));
        assert!(!catches(command | NSEventModifierFlags::Shift, false));
        assert!(catches(NSEventModifierFlags::empty(), true));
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
