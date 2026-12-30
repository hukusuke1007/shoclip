//! 16 の升目に引いた線の印。

use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_app_kit::{NSBezierPath, NSColor, NSImage, NSLineCapStyle, NSLineJoinStyle};
use objc2_core_foundation::{CGPoint, CGSize};
use objc2_foundation::NSRect;

type Line = &'static [(f64, f64)];
pub const CHECK: &[Line] = &[&[(3.0, 8.5), (6.5, 12.0), (13.0, 4.5)]];
pub const FOLDER: &[Line] = &[&[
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
/// ロボットの顔。設定の一覧（`Panes.tsx`）と揃える。
pub const AGENT: &[Line] = &[
    &[
        (5.0, 5.0),
        (11.0, 5.0),
        (12.8, 5.7),
        (13.5, 7.5),
        (13.5, 11.0),
        (12.8, 12.8),
        (11.0, 13.5),
        (5.0, 13.5),
        (3.2, 12.8),
        (2.5, 11.0),
        (2.5, 7.5),
        (3.2, 5.7),
        (5.0, 5.0),
    ],
    &[(8.0, 5.0), (8.0, 2.2)],
    &[(6.0, 8.4), (6.0, 10.0)],
    &[(10.0, 8.4), (10.0, 10.0)],
    &[(0.9, 8.4), (0.9, 10.2)],
    &[(15.1, 8.4), (15.1, 10.2)],
];

/// `gap` は、右に続く文字との間。
pub fn glyph(
    lines: &'static [Line],
    side: f64,
    gap: f64,
    color: Retained<NSColor>,
) -> Retained<NSImage> {
    let draw = block2::RcBlock::new(move |_: NSRect| {
        color.setStroke();
        let scale = side / 16.0;
        let at = |(x, y): (f64, f64)| CGPoint::new(x * scale, y * scale);
        for line in lines {
            let path = NSBezierPath::new();
            path.moveToPoint(at(line[0]));
            for point in &line[1..] {
                path.lineToPoint(at(*point));
            }
            path.setLineWidth(1.35);
            path.setLineCapStyle(NSLineCapStyle::Round);
            path.setLineJoinStyle(NSLineJoinStyle::Round);
            path.stroke();
        }
        Bool::YES
    });
    NSImage::imageWithSize_flipped_drawingHandler(CGSize::new(side + gap, side), true, &draw)
}
