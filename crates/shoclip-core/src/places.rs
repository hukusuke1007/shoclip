//! エージェントが選べる画面と窓。座標は、すべての画面を通した位置で、左上が原点。

use crate::geometry::{Point, Rect, Size};

#[derive(Debug, Clone, PartialEq)]
pub struct Display {
    pub id: u32,
    pub place: Rect,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Window {
    pub id: u32,
    pub app: String,
    pub title: String,
    pub place: Rect,
}

/// 窓が一番大きく重なっている画面と、その画面の中での、窓の見えている範囲。
#[must_use]
pub fn shown_on(window: Rect, displays: &[Display]) -> Option<(u32, Rect)> {
    let shown = displays.iter().filter_map(|display| {
        let Rect { x, y, .. } = display.place;
        let size = Size {
            width: display.place.width,
            height: display.place.height,
        };
        let shown = part(
            Rect::new(window.x - x, window.y - y, window.width, window.height),
            size,
        )?;
        Some((display.id, shown))
    });
    shown.max_by(|(_, a), (_, b)| (a.width * a.height).total_cmp(&(b.width * b.height)))
}

/// `region` のうち、大きさ `size` の中にある所。押し間違いほど小さければ `None`。
#[must_use]
pub fn part(region: Rect, size: Size) -> Option<Rect> {
    let sides = [region.x, region.y, region.width, region.height];
    if sides.iter().any(|side| !side.is_finite()) || region.width < 0.0 || region.height < 0.0 {
        return None;
    }
    let (from, to) = (
        Point {
            x: region.x,
            y: region.y,
        },
        Point {
            x: region.right(),
            y: region.bottom(),
        },
    );
    Some(Rect::dragged(from, to, size)).filter(|part| !part.is_click())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Size = Size {
        width: 1000.0,
        height: 800.0,
    };

    #[test]
    fn a_window_is_found_on_the_display_that_shows_most_of_it() {
        let displays = [(1, 0.0), (2, 1000.0)].map(|(id, x)| Display {
            id,
            place: Rect::new(x, 0.0, 1000.0, 800.0),
        });
        let across = Rect::new(900.0, 100.0, 400.0, 300.0);
        let expected = Rect::new(0.0, 100.0, 300.0, 300.0);
        assert_eq!(shown_on(across, &displays), Some((2, expected)));

        let nowhere = Rect::new(5000.0, 0.0, 400.0, 300.0);
        assert_eq!(shown_on(nowhere, &displays), None);
    }

    #[test]
    fn a_region_is_cut_at_the_edges_and_strange_ones_are_refused() {
        let cut = part(Rect::new(900.0, -50.0, 400.0, 300.0), SIZE);
        assert_eq!(cut, Some(Rect::new(900.0, 0.0, 100.0, 250.0)));
        for strange in [
            Rect::new(0.0, 0.0, 5.0, 300.0),
            Rect::new(300.0, 300.0, -200.0, -200.0),
            Rect::new(f64::NAN, 0.0, 100.0, 100.0),
            Rect::new(2000.0, 0.0, 100.0, 100.0),
        ] {
            assert_eq!(part(strange, SIZE), None, "{strange:?}");
        }
    }
}
