//! 知らせの写真を差し出すカニ。形は `apps/desktop/app-icon.svg` と揃える。

use std::cell::Cell;
use std::f64::consts::PI;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSBezierPath, NSLineCapStyle, NSLineJoinStyle, NSShadow, NSView};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSPoint, NSRect};
use shoclip_core::geometry::Rect;

use super::parts::{Color, rect};

/// カニの絵の一辺。
pub(super) const CRAB: f64 = 92.0;
/// ハサミを開くと、絵の外にはみ出す分。
const SPARE: f64 = 8.0;
/// 絵の座標（SVG の `viewBox`）の1が、何ポイントになるか。
const SCALE: f64 = CRAB / 24.0;
/// 写真を渡している間に、ハサミを開く角度。
const OPEN: f64 = 14.0;
/// 処理中に、ハサミを揺らす角度。
const NIP: f64 = 8.0;

pub(super) struct Pose {
    /// ハサミを外へ開いた角度
    angle: Cell<f64>,
    is_sad: bool,
}

define_class!(
    // SAFETY: `NSView` を継ぐ決まりを守り、`Drop` も実装しない。
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShoClipCrab"]
    #[ivars = Pose]
    pub(super) struct Crab;

    impl Crab {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }

        /// 重なっている写真を、つかめるようにする。
        #[unsafe(method_id(hitTest:))]
        fn hit(&self, _at: NSPoint) -> Option<Retained<NSView>> {
            None
        }

        #[unsafe(method(drawRect:))]
        fn draw(&self, _dirty: NSRect) {
            self.paint();
        }
    }
);

impl Crab {
    /// `x` と `y` は、絵の左上。
    pub fn new(x: f64, y: f64, is_sad: bool, mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Pose {
            angle: Cell::new(0.0),
            is_sad,
        });
        let side = CRAB + SPARE * 2.0;
        let place = Rect::new(x - SPARE, y - SPARE, side, side);
        // SAFETY: `NSView` の決まった初期化を呼ぶだけ。
        let crab: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: rect(place)] };
        // 写真とガラスより手前にいることが分かるように、薄い影を落とす。
        crab.setWantsLayer(true);
        let shadow = NSShadow::new();
        shadow.setShadowColor(Some(&Color::DARK.fade(0.3)));
        shadow.setShadowBlurRadius(4.0);
        shadow.setShadowOffset(CGSize::new(0.0, -1.0));
        crab.setShadow(Some(&shadow));
        crab
    }

    /// 同じ大きさと表情の、もう1匹。
    pub fn twin(&self) -> Retained<Self> {
        Self::new(0.0, 0.0, self.ivars().is_sad, self.mtm())
    }

    /// 絵のある所。親の座標で返す。
    pub fn body(&self) -> CGRect {
        let (top, end) = (at(2.6, 8.0), at(21.4, 21.7));
        let origin = self.frame().origin;
        CGRect::new(
            CGPoint::new(origin.x + top.x, origin.y + top.y),
            CGSize::new(end.x - top.x, end.y - top.y),
        )
    }

    pub fn open(&self, is_open: bool) {
        self.turn(if is_open { OPEN } else { 0.0 });
    }

    /// ハサミを揺らす。`at` は、1回りの中の 0 から 1。0 と 1 で、止まった形になる。
    pub fn nip(&self, at: f64) {
        self.turn(NIP * (at * PI).sin().powi(2));
    }

    fn turn(&self, angle: f64) {
        self.ivars().angle.set(angle);
        self.setNeedsDisplay(true);
    }

    fn paint(&self) {
        let Pose { angle, is_sad } = self.ivars();
        let claws = [false, true].map(|flips| claw(angle.get(), flips));
        let body = body();
        let paint = |color: Color, tip: f64, arm: f64| {
            color.ns().set();
            for (pincer, wrist) in &claws {
                stroke(pincer, tip);
                pincer.fill();
                stroke(wrist, arm);
            }
            body.fill();
        };
        // どの背景でも見えるように、暗い縁を付ける。
        paint(Color::DARK, 1.62, 3.12);
        stroke(&body, 0.72);
        paint(Color::WHITE, 0.9, 2.4);

        Color::DARK.ns().set();
        for x in [8.5, 15.5] {
            let (from, side) = (at(x - 1.35, 14.85), 2.7 * SCALE);
            let eye = NSRect::new(from, CGSize::new(side, side));
            NSBezierPath::bezierPathWithOvalInRect(eye).fill();
        }
        let (corner, middle) = if *is_sad { (18.9, 17.9) } else { (17.7, 18.7) };
        let mouth = NSBezierPath::new();
        mouth.moveToPoint(at(10.5, corner));
        mouth.curveToPoint_controlPoint1_controlPoint2(
            at(13.5, corner),
            at(11.1, middle),
            at(12.9, middle),
        );
        stroke(&mouth, 1.0);
    }
}

fn at(x: f64, y: f64) -> CGPoint {
    CGPoint::new(x * SCALE + SPARE, y * SCALE + SPARE)
}

fn stroke(path: &NSBezierPath, width: f64) {
    path.setLineWidth(width * SCALE);
    path.setLineCapStyle(NSLineCapStyle::Round);
    path.setLineJoinStyle(NSLineJoinStyle::Round);
    path.stroke();
}

/// 片方のハサミと腕。左を描き、`flips` なら右へ裏返す。腕の付け根を中心に、`angle` 度だけ外へ開く。
fn claw(angle: f64, flips: bool) -> (Retained<NSBezierPath>, Retained<NSBezierPath>) {
    let (sin, cos) = (-angle).to_radians().sin_cos();
    let put = |x: f64, y: f64| {
        let (x, y) = (x - 5.0, y - 14.0);
        let (x, y) = (x * cos - y * sin + 5.0, x * sin + y * cos + 14.0);
        at(if flips { 24.0 - x } else { x }, y)
    };
    let pincer = NSBezierPath::new();
    pincer.moveToPoint(put(4.86, 7.39));
    // 中心 (5.005, 7.003)、半径 3.5 の円から、刃の間を切り欠いた形。
    let (from, sweep) = (-46.6_f64, 312.9);
    for step in 0..=60 {
        let turn = (from + sweep * f64::from(step) / 60.0).to_radians();
        pincer.lineToPoint(put(5.005 + 3.5 * turn.cos(), 7.003 + 3.5 * turn.sin()));
    }
    pincer.closePath();
    let arm = NSBezierPath::new();
    arm.moveToPoint(put(5.6, 14.5));
    arm.curveToPoint_controlPoint1_controlPoint2(put(4.9, 10.0), put(4.9, 13.2), put(4.7, 12.0));
    (pincer, arm)
}

fn body() -> Retained<NSBezierPath> {
    let path = NSBezierPath::new();
    let curve = |to, one, two| path.curveToPoint_controlPoint1_controlPoint2(to, one, two);
    path.moveToPoint(at(2.6, 20.6));
    curve(at(12.0, 11.6), at(2.6, 15.0), at(6.4, 11.6));
    curve(at(21.4, 20.6), at(17.6, 11.6), at(21.4, 15.0));
    curve(at(20.3, 21.7), at(21.4, 21.3), at(20.9, 21.7));
    path.lineToPoint(at(3.7, 21.7));
    curve(at(2.6, 20.6), at(3.1, 21.7), at(2.6, 21.3));
    path.closePath();
    path
}
