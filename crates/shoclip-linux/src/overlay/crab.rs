//! 知らせの写真を差し出すカニ。形は `apps/desktop/app-icon.svg` と揃える。

use std::f64::consts::PI;

use shoclip_core::geometry::{Point, Rect};

use super::pen::{Color, Pen};

/// カニの絵の一辺。
pub(super) const CRAB: f64 = 92.0;
/// 絵の座標（SVG の `viewBox`）の1が、何ポイントになるか。
const SCALE: f64 = CRAB / 24.0;
/// 写真を渡している間に、ハサミを開く角度。
pub(super) const OPEN: f64 = 14.0;
/// 処理中に、ハサミを揺らす角度。
const NIP: f64 = 8.0;

/// 揺らしている途中の、ハサミの角度。`at` は、1回りの中の 0 から 1。0 と 1 で、止まった形になる。
pub(super) fn nip(at: f64) -> f64 {
    NIP * (at * PI).sin().powi(2)
}

/// 絵のある所。`x` と `y` は、絵の左上。
pub(super) fn body(x: f64, y: f64) -> Rect {
    let at = |value: f64| value * SCALE;
    Rect::new(x + at(2.6), y + at(8.0), at(18.8), at(13.7))
}

/// `angle` は、ハサミを外へ開いた角度。
pub(super) fn draw(pen: &Pen<'_>, (x, y): (f64, f64), angle: f64, is_sad: bool) {
    let _ = pen.0.save();
    pen.0.translate(x, y);
    pen.0.scale(SCALE, SCALE);
    let paint = |color: Color, tip: f64, arm: f64, rim: Option<f64>| {
        pen.dip(color, 1.0);
        for flips in [false, true] {
            pincer(pen, angle, flips);
            pen.stroke(tip);
            let _ = pen.0.fill();
            wrist(pen, angle, flips);
            pen.stroke(arm);
            pen.0.new_path();
        }
        shell(pen);
        if let Some(rim) = rim {
            pen.stroke(rim);
        }
        let _ = pen.0.fill();
    };
    // どの背景でも見えるように、暗い縁を付ける。
    paint(Color::DARK, 1.62, 3.12, Some(0.72));
    paint(Color::WHITE, 0.9, 2.4, None);

    for x in [8.5, 15.5] {
        pen.dot(Point { x, y: 16.2 }, 1.35, Color::DARK);
    }
    let (corner, middle) = if is_sad { (18.9, 17.9) } else { (17.7, 18.7) };
    pen.0.new_path();
    pen.0.move_to(10.5, corner);
    pen.0.curve_to(11.1, middle, 12.9, middle, 13.5, corner);
    pen.dip(Color::DARK, 1.0);
    pen.stroke(1.0);
    pen.0.new_path();
    let _ = pen.0.restore();
}

/// 左を描き、`flips` なら右へ裏返す。腕の付け根を中心に、`angle` 度だけ外へ開く。
fn put(x: f64, y: f64, angle: f64, flips: bool) -> (f64, f64) {
    let (sin, cos) = (-angle).to_radians().sin_cos();
    let (x, y) = (x - 5.0, y - 14.0);
    let (x, y) = (x * cos - y * sin + 5.0, x * sin + y * cos + 14.0);
    (if flips { 24.0 - x } else { x }, y)
}

fn pincer(pen: &Pen<'_>, angle: f64, flips: bool) {
    pen.0.new_path();
    let line = |x, y| {
        let (x, y) = put(x, y, angle, flips);
        pen.0.line_to(x, y);
    };
    line(4.86, 7.39);
    // 中心 (5.005, 7.003)、半径 3.5 の円から、刃の間を切り欠いた形。
    let (from, sweep) = (-46.6_f64, 312.9);
    for step in 0..=60 {
        let turn = (from + sweep * f64::from(step) / 60.0).to_radians();
        line(5.005 + 3.5 * turn.cos(), 7.003 + 3.5 * turn.sin());
    }
    pen.0.close_path();
}

fn wrist(pen: &Pen<'_>, angle: f64, flips: bool) {
    let put = |x, y| put(x, y, angle, flips);
    pen.0.new_path();
    let (x, y) = put(5.6, 14.5);
    pen.0.move_to(x, y);
    let [one, two, end] = [put(4.9, 13.2), put(4.7, 12.0), put(4.9, 10.0)];
    pen.0.curve_to(one.0, one.1, two.0, two.1, end.0, end.1);
}

fn shell(pen: &Pen<'_>) {
    pen.0.new_path();
    pen.0.move_to(2.6, 20.6);
    pen.0.curve_to(2.6, 15.0, 6.4, 11.6, 12.0, 11.6);
    pen.0.curve_to(17.6, 11.6, 21.4, 15.0, 21.4, 20.6);
    pen.0.curve_to(21.4, 21.3, 20.9, 21.7, 20.3, 21.7);
    pen.0.line_to(3.7, 21.7);
    pen.0.curve_to(3.1, 21.7, 2.6, 21.3, 2.6, 20.6);
    pen.0.close_path();
}
