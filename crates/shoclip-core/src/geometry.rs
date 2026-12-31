//! 範囲と、範囲のそばに出すものの位置。
//!
//! 座標はどれも、左上が原点で下向きが正。単位はポイント（2倍の画面では1ポイントが2ピクセル）。

use crate::limits::{GIF_SIDE, MIN_SIDE, VIDEO_BOX};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    #[must_use]
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    #[must_use]
    pub const fn right(self) -> f64 {
        self.x + self.width
    }

    #[must_use]
    pub const fn bottom(self) -> f64 {
        self.y + self.height
    }

    /// ドラッグした範囲。画面の外には出ず、端はポイントの境目に揃う。
    #[must_use]
    pub fn dragged(from: Point, to: Point, screen: Size) -> Self {
        let x = |value: f64| value.clamp(0.0, screen.width).round();
        let y = |value: f64| value.clamp(0.0, screen.height).round();
        let (left, right) = (x(from.x.min(to.x)), x(from.x.max(to.x)));
        let (top, bottom) = (y(from.y.min(to.y)), y(from.y.max(to.y)));
        Self::new(left, top, right - left, bottom - top)
    }

    /// 大きさを変えずに動かした範囲。画面の外には出ない。
    #[must_use]
    pub fn moved(self, by: Point, screen: Size) -> Self {
        let place = |at: f64, side: f64, end: f64| at.round().clamp(0.0, (end - side).max(0.0));
        Self {
            x: place(self.x + by.x, self.width, screen.width),
            y: place(self.y + by.y, self.height, screen.height),
            ..self
        }
    }

    /// `side` の端を `by` だけ動かした範囲。画面の外には出ず、`MIN_SIDE` より小さくならない。
    #[must_use]
    pub fn stretched(self, side: Side, by: Point, screen: Size) -> Self {
        let (left, right) = stretched(self.x, self.right(), side.x, by.x, screen.width);
        let (top, bottom) = stretched(self.y, self.bottom(), side.y, by.y, screen.height);
        Self::new(left, top, right - left, bottom - top)
    }

    /// 両方が入る、いちばん小さい範囲。
    #[must_use]
    fn with(self, other: Self) -> Self {
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        let (right, bottom) = (
            self.right().max(other.right()),
            self.bottom().max(other.bottom()),
        );
        Self::new(x, y, right - x, bottom - y)
    }

    /// 押しただけで、範囲を引いていない。
    #[must_use]
    pub fn is_click(self) -> bool {
        self.width < MIN_SIDE || self.height < MIN_SIDE
    }

    /// 選んでいる間に出す大きさ。
    #[must_use]
    pub fn label(self) -> String {
        format!("{} × {}", self.width, self.height)
    }
}

/// 大きさを変えるときに、つかんだ端。-1 は左か上、1 は右か下、0 はそのまま。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Side {
    pub x: i8,
    pub y: i8,
}

impl Side {
    /// `area` の端の、`at` にあるもの。角から `reach` までは、縦と横の両方をつかむ。
    #[must_use]
    pub fn at(area: Rect, at: Point, reach: f64) -> Self {
        let near = |at: f64, start: f64, long: f64| {
            // 小さい範囲でも、辺の真ん中をつかめるようにする。
            let reach = reach.min(long / 3.0);
            i8::from(at > start + long - reach) - i8::from(at < start + reach)
        };
        Self {
            x: near(at.x, area.x, area.width),
            y: near(at.y, area.y, area.height),
        }
    }

    #[must_use]
    pub const fn is_corner(self) -> bool {
        self.x != 0 && self.y != 0
    }
}

fn stretched(start: f64, end: f64, side: i8, by: f64, limit: f64) -> (f64, f64) {
    match side {
        ..0 => (
            (start + by).round().clamp(0.0, (end - MIN_SIDE).max(0.0)),
            end,
        ),
        0 => (start, end),
        1.. => (
            start,
            (end + by)
                .round()
                .clamp((start + MIN_SIDE).min(limit), limit),
        ),
    }
}

/// 撮る範囲と、できる動画や画像の大きさ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    /// ディスプレイの中の位置（ポイント）
    pub source: Rect,
    /// できるものの大きさ（ピクセル）。動画なら、どちらも偶数
    pub width: u32,
    pub height: u32,
}

/// H.264 は偶数の大きさしか扱えない。1倍の画面で奇数の幅を選んだときは、右端と下端を1ピクセル詰める。
#[must_use]
pub fn frame(region: Rect, scale: f64) -> Frame {
    let even = |side: f64| ((side * scale / 2.0).floor() * 2.0).max(2.0);
    let (width, height) = (even(region.width), even(region.height));
    let source = Rect::new(region.x, region.y, width / scale, height / scale);

    let (long, short) = (f64::from(VIDEO_BOX.0), f64::from(VIDEO_BOX.1));
    let (most_width, most_height) = if width >= height {
        (long, short)
    } else {
        (short, long)
    };
    let ratio = (most_width / width).min(most_height / height).min(1.0);
    Frame {
        source,
        width: shrink(width, ratio),
        height: shrink(height, ratio),
    }
}

/// まとめた動画の中で、1つの動画を置く所（ピクセル）。どれも偶数
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Patch {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// 途中で範囲の大きさを変えた録画を、1つにまとめるときの大きさと、それぞれを置く所。
///
/// どの範囲も入る大きさにして、画面の上での位置と大きさの関係を保つ。
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn joined(regions: &[Rect], scale: f64) -> (Frame, Vec<Patch>) {
    let all = regions.iter().copied().reduce(Rect::with);
    let all = frame(all.unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0)), scale);
    let (across, down) = (
        f64::from(all.width) / all.source.width,
        f64::from(all.height) / all.source.height,
    );
    let even = |at: f64| ((at / 2.0).round() as u32) * 2;
    let place = |from: f64, side: f64, ratio: f64, whole: u32| {
        let side = shrink(side, ratio).min(whole);
        (even(from * ratio).min(whole - side), side)
    };
    let patches = regions.iter().map(|region| {
        let (x, width) = place(region.x - all.source.x, region.width, across, all.width);
        let (y, height) = place(region.y - all.source.y, region.height, down, all.height);
        Patch {
            x,
            y,
            width,
            height,
        }
    });
    (all, patches.collect())
}

/// 画像を撮る範囲。縮めず、画面のピクセルをそのまま残す。
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn still(region: Rect, scale: f64) -> Frame {
    let pixels = |side: f64| ((side * scale).round() as u32).max(1);
    Frame {
        source: region,
        width: pixels(region.width),
        height: pixels(region.height),
    }
}

/// GIF の大きさ。2倍の画面でも、見た目の大きさ（ポイント）で作る。
#[must_use]
pub fn gif_size(source: Rect) -> (u32, u32) {
    let ratio = (f64::from(GIF_SIDE) / source.width.max(source.height)).min(1.0);
    (shrink(source.width, ratio), shrink(source.height, ratio))
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn shrink(side: f64, ratio: f64) -> u32 {
    ((side * ratio / 2.0).round() as u32).max(1) * 2
}

const GAP: f64 = 12.0;
const EDGE: f64 = 8.0;

/// 範囲のすぐ下に、右端を揃えて置く。下に空きがなければ上、上にもなければ範囲の内側。
///
/// `area` は、メニューバーを除いた画面。
#[must_use]
pub fn beside(region: Rect, size: Size, area: Rect) -> Point {
    let x = (region.right() - size.width)
        .min(area.right() - EDGE - size.width)
        .max(area.x + EDGE);
    let below = region.bottom() + GAP;
    let above = region.y - GAP - size.height;
    let y = if below + size.height <= area.bottom() - EDGE {
        below
    } else if above >= area.y + EDGE {
        above
    } else {
        region.bottom().min(area.bottom()) - GAP - EDGE - size.height
    };
    Point { x, y }
}

/// 並べたときの間。
const SPACE: f64 = 12.0;

/// `region` の左端に揃えた、`place` の横の位置。範囲が狭くて、右端の `bar` に近づきすぎるなら、`bar` の左に並べる。
/// 左に空きがなければ右。
#[must_use]
pub fn opposite(region: Rect, place: Rect, bar: Rect, area: Rect) -> f64 {
    let x = region
        .x
        .min(area.right() - EDGE - place.width)
        .max(area.x + EDGE);
    let is_level = place.y < bar.bottom() && place.bottom() > bar.y;
    let is_near = x + place.width + SPACE > bar.x && x < bar.right() + SPACE;
    if !(is_level && is_near) {
        return x;
    }
    let left = bar.x - SPACE - place.width;
    if left >= area.x + EDGE {
        left
    } else {
        bar.right() + SPACE
    }
}

/// `place` が `others` に重なるなら、重ならない所へずらす。横を先に、近い順に探す。`area` に空きがなければ
/// 動かさない。
#[must_use]
pub fn apart(place: Rect, others: &[Rect], area: Rect) -> Point {
    let is_clear = |at: Rect| {
        others.iter().all(|other| {
            at.x >= other.right()
                || at.right() <= other.x
                || at.y >= other.bottom()
                || at.bottom() <= other.y
        })
    };
    let from = Point {
        x: place.x,
        y: place.y,
    };
    if is_clear(place) {
        return from;
    }
    let near = |at: f64, side: f64, start: fn(&Rect) -> f64, end: fn(&Rect) -> f64| {
        let next = others
            .iter()
            .flat_map(move |other| [end(other) + SPACE, start(other) - SPACE - side]);
        std::iter::once(at).chain(next).collect::<Vec<_>>()
    };
    let xs = near(place.x, place.width, |one| one.x, |one| one.right());
    let ys = near(place.y, place.height, |one| one.y, |one| one.bottom());
    let far = |at: &Rect| ((at.y - from.y).abs(), (at.x - from.x).abs());
    ys.iter()
        .flat_map(|y| {
            xs.iter().map(|x| Rect {
                x: *x,
                y: *y,
                ..place
            })
        })
        .filter(|at| {
            let is_inside = at.x >= area.x
                && at.right() <= area.right()
                && at.y >= area.y
                && at.bottom() <= area.bottom();
            is_inside && is_clear(*at)
        })
        .min_by(|one, other| {
            let ((y, x), (other_y, other_x)) = (far(one), far(other));
            y.total_cmp(&other_y).then(x.total_cmp(&other_x))
        })
        .map_or(from, |at| Point { x: at.x, y: at.y })
}

/// 十字の右下に置く。画面の端では、反対側へ移す。
#[must_use]
pub fn near_pointer(pointer: Point, size: Size, screen: Size) -> Point {
    let place = |at: f64, side: f64, end: f64| {
        if at + 16.0 + side <= end - 4.0 {
            at + 16.0
        } else {
            at - 16.0 - side
        }
    };
    Point {
        x: place(pointer.x, size.width, screen.width),
        y: place(pointer.y, size.height, screen.height),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_line_up_side_by_side() {
        let area = Rect::new(0.0, 30.0, 1000.0, 570.0);
        let card = |x, y| Rect::new(x, y, 200.0, 180.0);
        let put = |place, others: &[Rect]| {
            let Point { x, y } = apart(place, others, area);
            (x, y)
        };

        assert_eq!(
            put(card(400.0, 300.0), &[card(100.0, 300.0)]),
            (400.0, 300.0)
        );
        assert_eq!(
            put(card(400.0, 300.0), &[card(400.0, 300.0)]),
            (612.0, 300.0)
        );
        // 右に空きがなければ左、その左にもあれば、さらに左。
        assert_eq!(
            put(card(790.0, 300.0), &[card(790.0, 300.0)]),
            (578.0, 300.0)
        );
        assert_eq!(
            put(
                card(790.0, 300.0),
                &[card(790.0, 300.0), card(578.0, 300.0)]
            ),
            (366.0, 300.0)
        );
        // 横がいっぱいなら、上下にずらす。画面に入らなければ、重ねる。
        let wide = Rect::new(0.0, 300.0, 1000.0, 180.0);
        assert_eq!(put(card(400.0, 300.0), &[wide]), (400.0, 108.0));
        assert_eq!(put(card(400.0, 300.0), &[area]), (400.0, 300.0));
    }

    #[test]
    fn an_image_keeps_every_pixel() {
        let region = Rect::new(3.0, 5.0, 2001.0, 1333.0);

        let sizes = [1.0, 2.0].map(|scale| still(region, scale));
        assert_eq!(
            sizes.map(|one| (one.width, one.height)),
            [(2001, 1333), (4002, 2666)]
        );
        assert_eq!(sizes[1].source, region);
    }

    const SCREEN: Size = Size {
        width: 1440.0,
        height: 900.0,
    };
    const AREA: Rect = Rect::new(0.0, 30.0, 1440.0, 870.0);
    const BAR: Size = Size {
        width: 200.0,
        height: 40.0,
    };

    const fn at(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    #[test]
    fn every_direction_of_drag_gives_the_same_region() {
        let expected = Rect::new(100.0, 200.0, 300.0, 150.0);
        for (from, to) in [
            (at(100.0, 200.0), at(400.0, 350.0)),
            (at(400.0, 350.0), at(100.0, 200.0)),
            (at(400.0, 200.0), at(100.0, 350.0)),
            (at(99.6, 200.4), at(400.4, 349.7)),
        ] {
            assert_eq!(Rect::dragged(from, to, SCREEN), expected);
        }
    }

    #[test]
    fn a_drag_past_the_edge_stops_at_the_edge() {
        let region = Rect::dragged(at(1300.0, 800.0), at(1600.0, -20.0), SCREEN);

        assert_eq!(region, Rect::new(1300.0, 0.0, 140.0, 800.0));
    }

    #[test]
    fn a_moved_region_keeps_its_size_and_stays_on_the_display() {
        let region = Rect::new(100.0, 200.0, 300.0, 150.0);

        for (by, x, y) in [
            (at(10.4, -20.6), 110.0, 179.0),
            (at(-500.0, -500.0), 0.0, 0.0),
            (at(5000.0, 5000.0), 1140.0, 750.0),
        ] {
            assert_eq!(region.moved(by, SCREEN), Rect::new(x, y, 300.0, 150.0));
        }
    }

    #[test]
    fn a_region_grows_from_the_side_that_was_grabbed() {
        let region = Rect::new(100.0, 200.0, 300.0, 150.0);
        let pull = |x, y, by| region.stretched(Side { x, y }, by, SCREEN);

        assert_eq!(
            pull(1, 0, at(50.4, 90.0)),
            Rect::new(100.0, 200.0, 350.0, 150.0)
        );
        assert_eq!(
            pull(-1, -1, at(-20.0, -30.0)),
            Rect::new(80.0, 170.0, 320.0, 180.0)
        );
        // 画面の端と、いちばん小さい大きさで止まる。
        assert_eq!(
            pull(1, 1, at(9000.0, 9000.0)),
            Rect::new(100.0, 200.0, 1340.0, 700.0)
        );
        assert_eq!(
            pull(-1, 1, at(9000.0, -9000.0)),
            Rect::new(384.0, 200.0, 16.0, 16.0)
        );
    }

    #[test]
    fn a_corner_is_grabbed_near_the_end_of_an_edge() {
        let region = Rect::new(100.0, 200.0, 300.0, 30.0);
        let side = |x, y| {
            let Side { x, y } = Side::at(region, at(x, y), 14.0);
            (x, y)
        };

        assert_eq!(side(95.0, 195.0), (-1, -1));
        assert_eq!(side(110.0, 195.0), (-1, -1));
        assert_eq!(side(250.0, 195.0), (0, -1));
        assert_eq!(side(405.0, 215.0), (1, 0));
        assert_eq!(side(405.0, 235.0), (1, 1));
    }

    #[test]
    fn a_recording_that_grew_keeps_its_place_on_the_screen() {
        let small = Rect::new(0.0, 0.0, 300.0, 200.0);
        let wide = Rect::new(-100.0, 0.0, 700.0, 200.0);
        let (all, patches) = joined(&[small, wide], 2.0);

        assert_eq!((all.width, all.height), (1400, 400));
        assert_eq!(all.source, wide);
        let put = |x, width| Patch {
            x,
            y: 0,
            width,
            height: 400,
        };
        assert_eq!(patches, [put(200, 600), put(0, 1400)]);
    }

    #[test]
    fn a_joined_recording_stays_in_the_box() {
        let parts = [
            Rect::new(0.0, 0.0, 333.0, 201.0),
            Rect::new(-700.0, -500.0, 2001.0, 1101.0),
            Rect::new(-700.0, 300.0, 1033.0, 301.0),
        ];
        for scale in [1.0, 2.0] {
            let (all, patches) = joined(&parts, scale);
            assert!(all.width <= 1920 && all.height <= 1200);
            for one in patches {
                assert!(one.x + one.width <= all.width && one.y + one.height <= all.height);
                assert!(
                    [one.x, one.y, one.width, one.height]
                        .iter()
                        .all(|side| side % 2 == 0)
                );
            }
        }
    }

    #[test]
    fn a_tiny_drag_is_a_click() {
        assert!(Rect::new(0.0, 0.0, 300.0, 15.0).is_click());
        assert!(!Rect::new(0.0, 0.0, 16.0, 16.0).is_click());
    }

    #[test]
    fn a_retina_region_is_recorded_pixel_for_pixel() {
        let region = Rect::new(11.0, 7.0, 321.0, 201.0);
        let frame = frame(region, 2.0);

        assert_eq!(frame.source, region);
        assert_eq!((frame.width, frame.height), (642, 402));
    }

    #[test]
    fn an_odd_region_on_a_plain_display_loses_one_pixel_instead_of_being_scaled() {
        let frame = frame(Rect::new(11.0, 7.0, 321.0, 201.0), 1.0);

        assert_eq!(frame.source, Rect::new(11.0, 7.0, 320.0, 200.0));
        assert_eq!((frame.width, frame.height), (320, 200));
    }

    #[test]
    fn a_large_region_fits_in_the_box_and_keeps_its_shape() {
        let wide = frame(Rect::new(0.0, 0.0, 2048.0, 1152.0), 2.0);
        let tall = frame(Rect::new(0.0, 0.0, 600.0, 1100.0), 2.0);

        assert_eq!((wide.width, wide.height), (1920, 1080));
        assert_eq!((tall.width, tall.height), (1048, 1920));
    }

    #[test]
    fn a_gif_is_as_large_as_it_looks_up_to_the_limit() {
        assert_eq!(gif_size(Rect::new(0.0, 0.0, 760.0, 416.0)), (760, 416));
        assert_eq!(gif_size(Rect::new(0.0, 0.0, 2000.0, 1000.0)), (1000, 500));
    }

    #[test]
    fn the_bar_goes_below_then_above_then_inside() {
        let below = beside(Rect::new(98.0, 132.0, 760.0, 416.0), BAR, AREA);
        let above = beside(Rect::new(98.0, 300.0, 760.0, 580.0), BAR, AREA);
        let inside = beside(AREA, BAR, AREA);

        assert_eq!(below, at(658.0, 560.0));
        assert_eq!(above, at(658.0, 248.0));
        assert_eq!(inside, at(1232.0, 840.0));
    }

    /// `region` のそばの停止ボタンと、同じ高さに置いた、幅 100 のボタン。
    fn across(region: Rect) -> (Rect, Rect) {
        let Point { x, y } = beside(region, BAR, AREA);
        let bar = Rect::new(x, y, BAR.width, BAR.height);
        let place = Rect::new(0.0, y, 100.0, BAR.height);
        let x = opposite(region, place, bar, AREA);
        (bar, Rect { x, ..place })
    }

    #[test]
    fn the_cancel_button_goes_to_the_other_end_of_the_region() {
        let (_, cancel) = across(Rect::new(98.0, 132.0, 760.0, 416.0));

        assert_eq!(cancel, Rect::new(98.0, 560.0, 100.0, BAR.height));
    }

    #[test]
    fn the_cancel_button_goes_beside_the_bar_when_the_region_is_narrow() {
        let (_, left) = across(Rect::new(600.0, 132.0, 220.0, 160.0));
        let (_, right) = across(Rect::new(0.0, 132.0, 120.0, 160.0));

        assert_eq!(left, Rect::new(508.0, 304.0, 100.0, BAR.height));
        assert_eq!(right, Rect::new(220.0, 304.0, 100.0, BAR.height));
    }

    #[test]
    fn the_cancel_button_stays_at_the_end_when_the_bar_is_carried_away() {
        let region = Rect::new(600.0, 132.0, 220.0, 160.0);
        let place = Rect::new(0.0, 304.0, 100.0, 40.0);
        let bar = Rect::new(600.0, 700.0, BAR.width, BAR.height);
        let x = opposite(region, place, bar, AREA);

        assert_eq!(Rect { x, ..place }, Rect { x: 600.0, ..place });
    }

    #[test]
    fn the_cancel_button_stays_on_the_display_and_off_the_bar() {
        for x in [-200.0, 0.0, 700.0, 1300.0, 1430.0] {
            for width in [10.0, 150.0, 300.0, 1440.0] {
                let region = Rect::new(x, 400.0, width, 40.0);
                let (bar, cancel) = across(region);
                let is_inside = cancel.x >= AREA.x && cancel.right() <= AREA.right();
                let is_apart = cancel.right() + 12.0 <= bar.x || bar.right() + 12.0 <= cancel.x;

                assert!(is_inside && is_apart, "{region:?}: {bar:?}, {cancel:?}");
            }
        }
    }

    #[test]
    fn the_bar_stays_on_the_display() {
        for region in [
            Rect::new(0.0, 40.0, 20.0, 20.0),
            Rect::new(1420.0, 880.0, 20.0, 20.0),
            Rect::new(-1440.0, 0.0, 20.0, 900.0),
        ] {
            let area = if region.x < 0.0 {
                Rect::new(-1440.0, 30.0, 1440.0, 870.0)
            } else {
                AREA
            };
            let place = beside(region, BAR, area);

            assert!(
                place.x >= area.x && place.x + BAR.width <= area.right(),
                "{place:?}"
            );
            assert!(
                place.y >= area.y && place.y + BAR.height <= area.bottom(),
                "{place:?}"
            );
        }
    }

    #[test]
    fn the_size_label_flips_at_the_corner() {
        let label = Size {
            width: 80.0,
            height: 26.0,
        };

        assert_eq!(
            near_pointer(at(100.0, 100.0), label, SCREEN),
            at(116.0, 116.0)
        );
        assert_eq!(
            near_pointer(at(1430.0, 890.0), label, SCREEN),
            at(1334.0, 848.0)
        );
    }
}
