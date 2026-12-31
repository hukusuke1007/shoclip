//! 録画中に出す、時間と停止ボタン。

use shoclip_core::clock::room;
use shoclip_core::geometry::{Point, Rect, Size};

use super::hud::{Part, Press, What};
use super::pen::{Color, Kind, MOVE, Pen, Words, middle};

pub(super) const TALL: f64 = 40.0;
pub(super) const PADDING: f64 = 12.0;
const HOLD: f64 = 28.0;
/// 停止の印の一辺と、文字との間。
const SQUARE: f64 = 12.0;
const APART: f64 = 6.0;

pub(super) struct Bar {
    time: Words,
    stop: Words,
    carry: String,
    /// 1時間までの幅を取り、桁が増えても停止ボタンを動かさない
    clock: f64,
}

struct Places {
    hold: Rect,
    clock: Rect,
    stop: Rect,
}

fn clock(time: &str) -> Words {
    Words::new(time, 17.0, Kind::Number)
}

impl Bar {
    pub fn new(time: &str, stop: &str, carry: &str) -> Self {
        Self {
            time: clock(time),
            stop: Words::new(stop, 13.0, Kind::Strong),
            carry: carry.to_owned(),
            clock: clock(room(time)).size().width,
        }
    }

    pub fn set_time(&mut self, time: &str) {
        self.time = clock(time);
    }

    fn places(&self) -> Places {
        let hold = Rect::new(4.0, 4.0, HOLD, 32.0);
        let clock = Rect::new(hold.right() + 4.0, 0.0, self.clock, TALL);
        let wide = SQUARE + APART + self.stop.size().width + 28.0;
        let stop = Rect::new(clock.right() + PADDING, 4.0, wide.ceil(), 32.0);
        Places { hold, clock, stop }
    }

    pub fn size(&self) -> Size {
        Size {
            width: self.places().stop.right() + 4.0,
            height: TALL,
        }
    }

    pub fn parts(&self) -> Vec<Part> {
        let Places { hold, stop, .. } = self.places();
        vec![
            Part::new(stop, What::Tell(Press::Stop), ""),
            Part::new(hold, What::Carry, &self.carry),
        ]
    }

    pub fn paint(&self, pen: &Pen<'_>, size: Size, hover: Option<What>) {
        let all = Rect::new(0.0, 0.0, size.width, size.height);
        pen.fill(all, PADDING, Color::DARK, 1.0);
        pen.edge(all, PADDING, (Color::RIM, 1.0), 1.0);
        let Places { hold, clock, stop } = self.places();
        pen.glyph(MOVE, 16.0, hold, Color::SUB);
        let (_, y) = middle(clock, 0.0, self.time.size().height);
        pen.write(&self.time, Point { x: clock.x, y }, Color::INK);

        let face = if hover == Some(What::Tell(Press::Stop)) {
            Color::STOP_HOVER
        } else {
            Color::STOP
        };
        pen.fill(stop, 6.0, face, 1.0);
        let words = self.stop.size();
        let (x, y) = middle(stop, SQUARE + APART + words.width, words.height);
        let (_, top) = middle(stop, SQUARE, SQUARE);
        pen.fill(Rect::new(x, top, SQUARE, SQUARE), 2.0, Color::WHITE, 1.0);
        let x = x + SQUARE + APART;
        pen.write(&self.stop, Point { x, y }, Color::INK);
    }
}
