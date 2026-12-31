//! 録画中に出す、中断するボタン。

use shoclip_core::geometry::{Point, Rect, Size};

use super::bar::{PADDING, TALL};
use super::hud::{Part, Press, What};
use super::pen::{CROSS, Color, Kind, Pen, Words, middle};

/// 印の一辺と、文字との間。
const MARK: f64 = 15.0;
const APART: f64 = 4.0;

pub(super) struct Cancel {
    title: Words,
    tip: String,
}

impl Cancel {
    pub fn new(title: &str, tip: &str) -> Self {
        Self {
            title: Words::new(title, 13.0, Kind::Strong),
            tip: tip.to_owned(),
        }
    }

    fn inner(&self) -> f64 {
        MARK + APART + self.title.size().width
    }

    pub fn size(&self) -> Size {
        Size {
            width: (self.inner() + PADDING * 2.0).ceil(),
            height: TALL,
        }
    }

    pub fn parts(&self, size: Size) -> Vec<Part> {
        let all = Rect::new(0.0, 0.0, size.width, size.height);
        vec![Part::new(all, What::Tell(Press::Cancel), &self.tip)]
    }

    pub fn paint(&self, pen: &Pen<'_>, size: Size, hover: Option<What>) {
        let all = Rect::new(0.0, 0.0, size.width, size.height);
        let face = if hover.is_some() {
            Color::HOVER
        } else {
            Color::DARK
        };
        pen.fill(all, PADDING, face, 1.0);
        pen.edge(all, PADDING, (Color::RIM, 1.0), 1.0);
        let (x, y) = middle(all, self.inner(), self.title.size().height);
        pen.glyph(CROSS, MARK, Rect::new(x, 0.0, MARK, TALL), Color::SUB);
        let x = x + MARK + APART;
        pen.write(&self.title, Point { x, y }, Color::INK);
    }
}
