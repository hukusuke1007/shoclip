//! 画像の切り抜き、縮小、重ね合わせ。

use std::thread;

/// 1画素のバイト数。B、G、R、使わない1バイトの順
const PIXEL: usize = 4;
/// 縮小の重みの合計
const WHOLE: u32 = 256;

/// ほかで持っている画像。行の間に余りがあってよい。
#[derive(Clone, Copy)]
pub(crate) struct View<'a> {
    pub pixels: &'a [u8],
    /// 次の行までのバイト数
    pub stride: usize,
    pub width: usize,
    pub height: usize,
}

/// 自分で持つ画像。行の間に余りはない。
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Image {
    pub(crate) pixels: Vec<u8>,
    pub(crate) width: usize,
    pub(crate) height: usize,
}

/// 切り抜く所（ピクセル）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Part {
    pub x: usize,
    pub y: usize,
    pub width: usize,
    pub height: usize,
}

impl<'a> View<'a> {
    fn row(&self, y: usize) -> &'a [u8] {
        &self.pixels[y * self.stride..][..self.width * PIXEL]
    }

    pub fn cut(self, part: Part) -> Self {
        let x = part.x.min(self.width.saturating_sub(1));
        let y = part.y.min(self.height.saturating_sub(1));
        Self {
            pixels: &self.pixels[y * self.stride + x * PIXEL..],
            stride: self.stride,
            width: part.width.clamp(1, self.width - x),
            height: part.height.clamp(1, self.height - y),
        }
    }

    /// `width` × `height` にする。縮めるときは、重なる画素をならす。
    pub fn scaled(self, width: usize, height: usize) -> Image {
        let row = width * PIXEL;
        let mut pixels = vec![0; row * height];
        if (width, height) == (self.width, self.height) {
            for (y, line) in pixels.chunks_exact_mut(row).enumerate() {
                line.copy_from_slice(self.row(y));
            }
        } else {
            let (across, down) = (spans(self.width, width), spans(self.height, height));
            let threads = thread::available_parallelism().map_or(1, |count| count.get().min(4));
            let rows = height.div_ceil(threads);
            thread::scope(|scope| {
                let parts = pixels.chunks_mut(row * rows).zip(down.chunks(rows));
                for (lines, down) in parts {
                    let across = &across;
                    scope.spawn(move || self.shrink(lines, across, down));
                }
            });
        }
        Image {
            pixels,
            width,
            height,
        }
    }

    fn shrink(self, lines: &mut [u8], across: &[Span], down: &[Span]) {
        let row = across.len() * PIXEL;
        let mut sums = vec![0_u32; row];
        for (line, span) in lines.chunks_exact_mut(row).zip(down) {
            sums.fill(0);
            for (at, weight) in span.weights.iter().enumerate() {
                let from = self.row(span.first + at);
                for (sum, span) in sums.as_chunks_mut::<PIXEL>().0.iter_mut().zip(across) {
                    let taken = from[span.first * PIXEL..].as_chunks::<PIXEL>().0;
                    for (pixel, part) in taken.iter().zip(&span.weights) {
                        for (sum, value) in sum.iter_mut().zip(pixel) {
                            *sum += u32::from(*value) * part * weight;
                        }
                    }
                }
            }
            for (to, sum) in line.iter_mut().zip(&sums) {
                *to = byte((*sum + WHOLE * WHOLE / 2) / (WHOLE * WHOLE));
            }
        }
    }
}

/// 縮めた後の1画素に、元の画素がどれだけ重なるか。
struct Span {
    first: usize,
    weights: Vec<u32>,
}

#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]
fn spans(from: usize, to: usize) -> Vec<Span> {
    let ratio = from as f64 / to as f64;
    let span = |at: usize| {
        let (start, end) = (at as f64 * ratio, (at + 1) as f64 * ratio);
        let first = (start.floor() as usize).min(from - 1);
        let last = (end.ceil() as usize).clamp(first + 1, from);
        let mut weights: Vec<u32> = (first..last)
            .map(|one| {
                let cover = end.min((one + 1) as f64) - start.max(one as f64);
                (cover.max(0.0) / ratio * f64::from(WHOLE)).round() as u32
            })
            .collect();
        // 合計がずれると、一色の所にも縞が出る。
        let sum: u32 = weights.iter().sum();
        if let Some(most) = weights.iter_mut().max() {
            *most = (*most + WHOLE).saturating_sub(sum);
        }
        Span { first, weights }
    };
    (0..to).map(span).collect()
}

#[allow(clippy::cast_possible_truncation)]
fn byte(value: u32) -> u8 {
    value.min(255) as u8
}

impl Image {
    pub(crate) fn black(width: usize, height: usize) -> Self {
        Self {
            pixels: [0, 0, 0, 255].repeat(width * height),
            width,
            height,
        }
    }

    /// `other` を、左上が (`x`, `y`) になるように写す。はみ出さないこと。
    pub(crate) fn put(&mut self, other: View<'_>, x: usize, y: usize) {
        let row = self.width * PIXEL;
        let lines = self.pixels.chunks_exact_mut(row).skip(y);
        for (at, line) in lines.take(other.height).enumerate() {
            line[x * PIXEL..][..other.width * PIXEL].copy_from_slice(other.row(at));
        }
    }

    pub(crate) fn view(&self) -> View<'_> {
        View {
            pixels: &self.pixels,
            stride: self.width * PIXEL,
            width: self.width,
            height: self.height,
        }
    }

    #[must_use]
    pub const fn size(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    /// 長いほうの辺を `side` までに縮める。元が小さければ、そのまま。
    #[must_use]
    pub(crate) fn within(self, side: f64) -> Self {
        let (width, height) = fit(self.width, self.height, side);
        if width == self.width {
            return self;
        }
        self.view().scaled(width, height)
    }

    /// 目に見える明るさの平均。0 から 1。
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn brightness(&self) -> f64 {
        let pixels = self.pixels.as_chunks::<PIXEL>().0;
        let sum: f64 = pixels
            .iter()
            .map(|&[b, g, r, _]| {
                f64::from(r).mul_add(0.3, f64::from(g).mul_add(0.59, f64::from(b) * 0.11))
            })
            .sum();
        sum / 255.0 / pixels.len().max(1) as f64
    }
}

/// 縦横の比を変えず、長いほうの辺を `side` までにした大きさ。
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]
pub(crate) fn fit(width: usize, height: usize, side: f64) -> (usize, usize) {
    let ratio = (side / width.max(height) as f64).min(1.0);
    let shrink = |length: usize| ((length as f64 * ratio).round() as usize).max(1);
    (shrink(width), shrink(height))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn plain(width: usize, height: usize, [r, g, b]: [u8; 3]) -> Image {
        Image {
            pixels: [b, g, r, 255].repeat(width * height),
            width,
            height,
        }
    }

    #[test]
    fn a_part_is_cut_from_an_image_with_padded_rows() {
        // 幅3、行の余り4バイト。画素には「行 × 10 + 列」を入れる。
        let mut pixels = Vec::new();
        for y in 0..3_u8 {
            for x in 0..3_u8 {
                pixels.extend([y * 10 + x; 4]);
            }
            pixels.extend([99; 4]);
        }
        let view = View {
            pixels: &pixels,
            stride: 16,
            width: 3,
            height: 3,
        };
        let part = view.cut(Part {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        });
        let image = part.scaled(2, 2);
        let firsts: Vec<u8> = image.pixels.iter().step_by(4).copied().collect();
        assert_eq!(firsts, [11, 12, 21, 22]);

        // はみ出した所は、ある分だけにする。
        let far = view.cut(Part {
            x: 2,
            y: 2,
            width: 9,
            height: 9,
        });
        assert_eq!((far.width, far.height), (1, 1));
    }

    #[test]
    fn shrinking_keeps_a_plain_color_and_mixes_neighbors() {
        let gray = plain(1920, 1081, [93, 93, 93]);
        let small = gray.view().scaled(1283, 721);
        assert!(
            small
                .pixels
                .as_chunks::<4>()
                .0
                .iter()
                .all(|one| one[0] == 93)
        );

        let mut stripes = plain(4, 2, [0, 0, 0]);
        for pixel in stripes.pixels.as_chunks_mut::<4>().0.iter_mut().step_by(2) {
            *pixel = [200; 4];
        }
        let small = stripes.view().scaled(2, 1);
        assert_eq!(small.pixels[0], 100);
    }

    #[test]
    fn a_smaller_picture_is_put_on_a_black_one() {
        let mut canvas = Image::black(4, 3);
        canvas.put(plain(2, 1, [255, 255, 255]).view(), 1, 1);
        let light: Vec<u8> = canvas.pixels.iter().step_by(4).copied().collect();
        assert_eq!(light, [0, 0, 0, 0, 0, 255, 255, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn a_large_picture_is_fit_and_a_small_one_is_kept() {
        assert_eq!(fit(1920, 1080, 432.0), (432, 243));
        assert_eq!(fit(300, 200, 432.0), (300, 200));
        assert_eq!(fit(4000, 2, 400.0), (400, 1));
    }
}
