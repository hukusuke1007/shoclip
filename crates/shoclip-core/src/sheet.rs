//! 代表のコマを1枚の画像に並べるときの、数と大きさ。

use crate::limits::PREVIEW_SIDE;

/// 1枚に並べる数と、枚数の上限。
pub const PER_SHEET: usize = 6;
pub const MOST_SHEETS: usize = 2;
pub const GAP: f64 = 8.0;
/// 見出しと、コマごとの時刻の行の高さ
pub const LINE: f64 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Layout {
    pub columns: usize,
    pub rows: usize,
    /// コマの大きさ
    pub width: f64,
    pub height: f64,
}

/// 縦横の比を変えず、元より大きくもせずに、`count` 枚を並べる。
#[must_use]
pub fn layout(count: usize, width: f64, height: f64) -> Layout {
    let (long, short) = match count {
        0 | 1 => (1, 1),
        2 => (2, 1),
        3 | 4 => (2, 2),
        _ => (3, 2),
    };
    // 横長のコマは縦に、縦長のコマは横に多く並べる。
    let (columns, rows) = if width >= height {
        (short, long)
    } else {
        (long, short)
    };
    #[allow(clippy::cast_precision_loss)]
    let room = |count: usize, extra: f64| (PREVIEW_SIDE - extra) / count as f64 - GAP;
    let ratio = (room(columns, GAP) / width)
        .min((room(rows, GAP + LINE) - LINE) / height)
        .min(1.0);
    Layout {
        columns,
        rows,
        width: (width * ratio).round(),
        height: (height * ratio).round(),
    }
}

impl Layout {
    /// 画像の大きさ。
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn size(self) -> (f64, f64) {
        (
            GAP + (self.width + GAP) * self.columns as f64,
            GAP + LINE + (self.height + LINE + GAP) * self.rows as f64,
        )
    }

    /// `at` 番目のコマの、時刻の行の左上。コマはその下に置く。
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn place(self, at: usize) -> (f64, f64) {
        (
            GAP + (self.width + GAP) * (at % self.columns) as f64,
            GAP + LINE + (self.height + LINE + GAP) * (at / self.columns) as f64,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_fits() {
        for (width, height) in [
            (1520.0, 832.0),
            (832.0, 1520.0),
            (1920.0, 200.0),
            (300.0, 200.0),
        ] {
            for count in 1..=PER_SHEET {
                let layout = layout(count, width, height);
                let (whole, tall) = layout.size();
                let (x, y) = layout.place(count - 1);

                assert!(
                    whole <= PREVIEW_SIDE + 2.0 && tall <= PREVIEW_SIDE + 2.0,
                    "{layout:?}"
                );
                assert!(
                    x + layout.width <= whole && y + LINE + layout.height <= tall,
                    "{layout:?}"
                );
                assert!(
                    (layout.width / layout.height - width / height).abs() < 0.1,
                    "{layout:?}"
                );
                assert!(layout.width <= width);
            }
        }
    }
}
