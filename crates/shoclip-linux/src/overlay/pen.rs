//! 色、形、文字。

use std::f64::consts::PI;

use gtk::cairo::{Context, ImageSurface, LineCap, LineJoin, Operator};
use gtk::pango::prelude::*;
use gtk::pango::{AttrFontFeatures, AttrList, EllipsizeMode, FontDescription, Layout, SCALE};
use gtk::prelude::*;
use shoclip_core::geometry::{Point, Rect, Size};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Color(pub u32);

impl Color {
    pub const DARK: Self = Self(0x1c_1c1e);
    pub const INK: Self = Self(0xf6_f6f7);
    pub const WHITE: Self = Self(0xff_ffff);
    pub const BAD: Self = Self(0x9c_2a12);
    pub const SUB: Self = Self(0xbc_bcc3);
    pub const RIM: Self = Self(0x6a_6a70);
    /// 暗い面のボタンに、マウスを載せたとき
    pub const HOVER: Self = Self(0x3a_3a3e);
    pub const STOP: Self = Self(0xd4_2a1e);
    pub const STOP_HOVER: Self = Self(0xb9_2015);
    pub const FRAME: Self = Self(0xff_4a3d);
    /// 範囲を選んでいる間に、画面にかぶせる色
    pub const DIM: Self = Self(0x0a_0e12);
}

/// 面の明るさと、その上の文字の色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Tone {
    Light,
    Dark,
}

impl Tone {
    /// 文字と印
    pub const fn ink(self) -> Color {
        match self {
            Self::Light => Color::DARK,
            Self::Dark => Color::WHITE,
        }
    }

    pub const fn paper(self) -> Color {
        match self {
            Self::Light => Color::WHITE,
            Self::Dark => Color::DARK,
        }
    }

    const fn rim(self) -> f64 {
        match self {
            Self::Light => 0.16,
            Self::Dark => 0.28,
        }
    }
}

/// 16 の升目に引いた線の印。
pub(super) type Glyph = &'static [&'static [(f64, f64)]];
pub(super) const CHECK: Glyph = &[&[(3.0, 8.5), (6.5, 12.0), (13.0, 4.5)]];
pub(super) const CROSS: Glyph = &[&[(4.2, 4.2), (11.8, 11.8)], &[(11.8, 4.2), (4.2, 11.8)]];
pub(super) const FOLDER: Glyph = &[&[
    (1.8, 12.3),
    (1.8, 3.6),
    (2.4, 3.0),
    (6.0, 3.0),
    (7.5, 4.8),
    (13.6, 4.8),
    (14.2, 5.4),
    (14.2, 12.6),
    (13.6, 13.2),
    (2.4, 13.2),
    (1.8, 12.3),
]];
pub(super) const TRASH: Glyph = &[
    &[(2.4, 4.3), (13.6, 4.3)],
    &[(6.0, 4.3), (6.0, 2.4), (10.0, 2.4), (10.0, 4.3)],
    &[(3.7, 4.3), (4.4, 13.8), (11.6, 13.8), (12.3, 4.3)],
    &[(6.6, 7.0), (6.8, 11.2)],
    &[(9.4, 7.0), (9.2, 11.2)],
];
pub(super) const GROW: Glyph = &[
    &[(7.0, 3.0), (3.0, 3.0), (3.0, 7.0)],
    &[(3.0, 3.0), (6.8, 6.8)],
    &[(9.0, 13.0), (13.0, 13.0), (13.0, 9.0)],
    &[(13.0, 13.0), (9.2, 9.2)],
];
pub(super) const SHRINK: Glyph = &[
    &[(6.8, 2.8), (6.8, 6.8), (2.8, 6.8)],
    &[(6.8, 6.8), (2.8, 2.8)],
    &[(9.2, 13.2), (9.2, 9.2), (13.2, 9.2)],
    &[(9.2, 9.2), (13.2, 13.2)],
];
pub(super) const MOVE: Glyph = &[
    &[(8.0, 1.6), (8.0, 14.4)],
    &[(1.6, 8.0), (14.4, 8.0)],
    &[(6.0, 3.6), (8.0, 1.6), (10.0, 3.6)],
    &[(6.0, 12.4), (8.0, 14.4), (10.0, 12.4)],
    &[(3.6, 6.0), (1.6, 8.0), (3.6, 10.0)],
    &[(12.4, 6.0), (14.4, 8.0), (12.4, 10.0)],
];

/// 描けなくても続けられるので、失敗は捨てる。
pub(super) struct Pen<'a>(pub &'a Context);

impl Pen<'_> {
    pub fn dip(&self, color: Color, alpha: f64) {
        let part = |shift: u32| f64::from(color.0 >> shift & 0xff) / 255.0;
        self.0.set_source_rgba(part(16), part(8), part(0), alpha);
    }

    /// 角の丸い四角の線を引く。
    pub fn round(&self, place: Rect, by: f64) {
        let by = by.min(place.width / 2.0).min(place.height / 2.0).max(0.0);
        let Rect { x, y, .. } = place;
        let (right, bottom) = (place.right(), place.bottom());
        self.0.new_sub_path();
        self.0.arc(right - by, y + by, by, -PI / 2.0, 0.0);
        self.0.arc(right - by, bottom - by, by, 0.0, PI / 2.0);
        self.0.arc(x + by, bottom - by, by, PI / 2.0, PI);
        self.0.arc(x + by, y + by, by, PI, PI * 1.5);
        self.0.close_path();
    }

    pub fn fill(&self, place: Rect, by: f64, color: Color, alpha: f64) {
        self.round(place, by);
        self.dip(color, alpha);
        let _ = self.0.fill();
    }

    /// 縁を、`place` の内側に付ける。
    pub fn edge(&self, place: Rect, by: f64, (color, alpha): (Color, f64), width: f64) {
        self.round(grown(place, -width / 2.0), by - width / 2.0);
        self.dip(color, alpha);
        self.0.set_line_width(width);
        let _ = self.0.stroke();
    }

    /// 知らせの面。
    pub fn plate(&self, place: Rect, by: f64, tone: Tone, alpha: f64) {
        self.fill(place, by, tone.paper(), alpha);
        self.edge(place, by, (tone.ink(), tone.rim()), 1.0);
    }

    /// `outer` のうち、`holes` を除いた所を塗る。
    pub fn around(&self, outer: Rect, holes: &[Rect], color: Color, alpha: f64) {
        let trace = |rect: Rect| self.0.rectangle(rect.x, rect.y, rect.width, rect.height);
        trace(outer);
        self.dip(color, alpha);
        let _ = self.0.fill();
        holes.iter().copied().for_each(trace);
        self.0.set_operator(Operator::Clear);
        let _ = self.0.fill();
        self.0.set_operator(Operator::Over);
    }

    pub fn dot(&self, middle: Point, radius: f64, color: Color) {
        self.0.new_sub_path();
        self.0.arc(middle.x, middle.y, radius, 0.0, PI * 2.0);
        self.dip(color, 1.0);
        let _ = self.0.fill();
    }

    pub fn shape(&self, points: &[(f64, f64)], color: Color) {
        self.path(points);
        self.0.close_path();
        self.dip(color, 1.0);
        let _ = self.0.fill();
    }

    fn path(&self, points: &[(f64, f64)]) {
        self.0.new_sub_path();
        for (x, y) in points {
            self.0.line_to(*x, *y);
        }
    }

    /// 端と角を丸くして、今の線を描く。
    pub fn stroke(&self, width: f64) {
        self.0.set_line_width(width);
        self.0.set_line_cap(LineCap::Round);
        self.0.set_line_join(LineJoin::Round);
        let _ = self.0.stroke_preserve();
    }

    /// `glyph` を、一辺 `side` で、`place` の真ん中に描く。
    pub fn glyph(&self, glyph: Glyph, side: f64, place: Rect, color: Color) {
        let (x, y) = middle(place, side, side);
        let scale = side / 16.0;
        for line in glyph {
            let at = |(across, down): &(f64, f64)| (x + across * scale, y + down * scale);
            self.path(&line.iter().map(at).collect::<Vec<_>>());
            self.dip(color, 1.0);
            self.stroke(1.35);
            self.0.new_path();
        }
    }

    /// `place` に、縦横の比を変えずに収める。
    pub fn picture(&self, picture: &ImageSurface, place: Rect, alpha: f64) {
        let place = fitted(picture, place);
        let _ = self.0.save();
        self.0.translate(place.x, place.y);
        let scale = place.width / f64::from(picture.width().max(1));
        self.0.scale(scale, scale);
        if self.0.set_source_surface(picture, 0.0, 0.0).is_ok() {
            let _ = self.0.paint_with_alpha(alpha);
        }
        let _ = self.0.restore();
    }

    /// 左上を `at` にして書く。
    pub fn write(&self, words: &Words, at: Point, color: Color) {
        self.dip(color, 1.0);
        self.0.move_to(at.x, at.y);
        pangocairo::functions::update_layout(self.0, &words.0);
        pangocairo::functions::show_layout(self.0, &words.0);
        self.0.new_path();
    }

    /// 今の線の内側だけに描く。
    pub fn inside(&self, paint: impl FnOnce()) {
        let _ = self.0.save();
        self.0.clip();
        paint();
        let _ = self.0.restore();
    }
}

/// `place` の真ん中に置いたときの、左上。
pub(super) fn middle(place: Rect, width: f64, height: f64) -> (f64, f64) {
    (
        place.x + (place.width - width) / 2.0,
        place.y + (place.height - height) / 2.0,
    )
}

/// 四方に `by` だけ広げる。負なら縮める。
pub(super) fn grown(place: Rect, by: f64) -> Rect {
    Rect::new(
        place.x - by,
        place.y - by,
        by.mul_add(2.0, place.width),
        by.mul_add(2.0, place.height),
    )
}

pub(super) fn fitted(picture: &ImageSurface, place: Rect) -> Rect {
    let width = f64::from(picture.width().max(1));
    let height = f64::from(picture.height().max(1));
    let scale = (place.width / width).min(place.height / height);
    let (width, height) = (width * scale, height * scale);
    let (x, y) = middle(place, width, height);
    Rect::new(x, y, width, height)
}

/// 1行の文字。
pub(super) struct Words(Layout);

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Plain,
    /// 少し太くする
    Strong,
    /// 少し太く、数字の幅を揃える
    Number,
    /// 数字の幅を揃える
    Small,
}

impl Words {
    pub fn new(text: &str, size: f64, kind: Kind) -> Self {
        let name = gtk::Settings::default().and_then(|settings| settings.gtk_font_name());
        let name = name.map_or_else(|| "sans-serif".into(), String::from);
        let mut font = FontDescription::from_string(&name);
        font.set_absolute_size(size * f64::from(SCALE));
        if matches!(kind, Kind::Strong | Kind::Number) {
            font.set_weight(gtk::pango::Weight::Medium);
        }
        let layout = Layout::new(&pangocairo::FontMap::default().create_context());
        layout.set_font_description(Some(&font));
        if matches!(kind, Kind::Number | Kind::Small) {
            let list = AttrList::new();
            list.insert(AttrFontFeatures::new("tnum=1"));
            layout.set_attributes(Some(&list));
        }
        layout.set_text(text);
        Self(layout)
    }

    /// `most` より長ければ、後ろを省く。
    pub fn within(self, most: f64) -> Self {
        if self.size().width > most {
            #[allow(clippy::cast_possible_truncation)]
            self.0.set_width((most * f64::from(SCALE)) as i32);
            self.0.set_ellipsize(EllipsizeMode::End);
        }
        self
    }

    pub fn size(&self) -> Size {
        let (width, height) = self.0.pixel_size();
        Size {
            width: f64::from(width),
            height: f64::from(height),
        }
    }
}
