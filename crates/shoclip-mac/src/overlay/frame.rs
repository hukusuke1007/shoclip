use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSPopUpMenuWindowLevel;
use shoclip_core::geometry::Rect;

use super::parts::{Boxed, Color, Panel};
use super::screen::Screen;

/// 枠と範囲の間。範囲の端にある文字と枠が重ならない。
const GAP: f64 = 1.0;
const LINE: f64 = 3.0;

/// 録画中の赤い枠。録画には映らない。片付けると消える。
pub struct Frame(Retained<Panel>);

impl Frame {
    #[must_use]
    pub fn show(screen: &Screen, region: Rect, mtm: MainThreadMarker) -> Self {
        let place = around(region, screen.whole());
        let panel = Panel::new(screen.place(place), NSPopUpMenuWindowLevel, false, mtm);
        // 枠の上でも、下にあるアプリを操作できる。
        panel.setIgnoresMouseEvents(true);
        let line = Boxed::new(Rect::new(0.0, 0.0, place.width, place.height), mtm);
        line.setWantsLayer(true);
        if let Some(layer) = line.layer() {
            layer.setBorderColor(Some(&Color::FRAME.ns().CGColor()));
            layer.setBorderWidth(LINE);
            layer.setCornerRadius(LINE + GAP);
        }
        panel.setContentView(Some(&line));
        panel.orderFrontRegardless();
        Self(panel)
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        self.0.orderOut(None);
    }
}

/// 範囲の外側。画面の端では、見えるように内側へ寄せる。
fn around(region: Rect, screen: Rect) -> Rect {
    let out = GAP + LINE;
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
        let frame = around(Rect::new(100.0, 200.0, 300.0, 150.0), SCREEN);

        assert_eq!(frame, Rect::new(96.0, 196.0, 308.0, 158.0));
    }

    #[test]
    fn the_line_stays_on_the_display() {
        assert_eq!(around(SCREEN, SCREEN), SCREEN);
    }
}
