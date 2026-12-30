//! GIF を書く。
//!
//! 画面の録画は、前の画像とほとんど同じ画像が続く。変わった所を囲む四角だけを書き、その中でも
//! 変わらない画素は透明にすると、大きさは元の数分の一になる。

use std::borrow::Cow;
use std::io::Write;

use color_quant::NeuQuant;
use gif::{DisposalMethod, Frame, Repeat};

/// 各色の差がこれ以下なら、同じ画素とみなす。H.264 で付いた細かなむらを、変化と数えないための幅。
const TOLERANCE: u8 = 6;
/// 1枚の色数。残りの1つを透明に使う。
const COLORS: usize = 255;
const TRANSPARENT: u8 = 255;
/// 色を選ぶときに見る画素の数の目安と、間引きの上限。少ない画素から間引くと、似ていない色になる。
const SAMPLES: usize = 50_000;
const MOST_SAMPLING: usize = 10;
/// これより短い枚は、ブラウザーが 0.1 秒に延ばして表示する（1/100 秒）。
const SHORTEST: u64 = 2;

type Bgra = [u8; 4];

pub(super) struct Encoder<W: Write> {
    output: gif::Encoder<W>,
    width: usize,
    height: usize,
    /// 今見えている画素の、減色する前の色
    shown: Vec<Bgra>,
    /// 次の画像が来て、出しておく長さが決まるのを待っている1枚
    waiting: Option<(Frame<'static>, u64)>,
}

impl<W: Write> Encoder<W> {
    pub fn new(output: W, (width, height): (u32, u32)) -> Result<Self, String> {
        let side = |value: u32| u16::try_from(value).map_err(|error| error.to_string());
        let mut output =
            gif::Encoder::new(output, side(width)?, side(height)?, &[]).map_err(text)?;
        output.set_repeat(Repeat::Infinite).map_err(text)?;
        Ok(Self {
            output,
            width: width as usize,
            height: height as usize,
            shown: Vec::new(),
            waiting: None,
        })
    }

    /// `seconds` は、この画像を出す時刻。
    pub fn push(&mut self, pixels: &[u8], seconds: f64) -> Result<(), String> {
        let (pixels, _) = pixels.as_chunks::<4>();
        let at = hundredths(seconds);
        if let Some((_, from)) = &self.waiting
            && at < from + SHORTEST
        {
            // 変化は、次の画像と一緒に書く。
            return Ok(());
        }
        let Some(area) = self.changed(pixels) else {
            return Ok(());
        };
        self.write(at)?;
        self.waiting = Some((self.paint(pixels, area), at));
        Ok(())
    }

    /// `seconds` は、全体の長さ。
    pub fn finish(mut self, seconds: f64) -> Result<(), String> {
        self.write(hundredths(seconds))?;
        let mut output = self
            .output
            .into_inner()
            .map_err(|error| error.to_string())?;
        output.flush().map_err(|error| error.to_string())
    }

    fn write(&mut self, until: u64) -> Result<(), String> {
        let Some((mut frame, from)) = self.waiting.take() else {
            return Ok(());
        };
        let length = until.saturating_sub(from).max(SHORTEST);
        frame.delay = u16::try_from(length).unwrap_or(u16::MAX);
        self.output.write_frame(&frame).map_err(text)
    }

    /// 変わった画素を囲む四角。
    fn changed(&self, pixels: &[Bgra]) -> Option<Area> {
        if self.shown.is_empty() {
            return Some(Area {
                left: 0,
                top: 0,
                right: self.width,
                bottom: self.height,
            });
        }
        let mut area: Option<Area> = None;
        let rows = pixels
            .chunks_exact(self.width)
            .zip(self.shown.chunks_exact(self.width));
        for (y, (new, old)) in rows.enumerate() {
            let differs = |(new, old): (&Bgra, &Bgra)| !is_same(*new, *old);
            // ほとんどの行は変わらないので、行ごとの比較で先に飛ばす。
            if new == old {
                continue;
            }
            let Some(left) = new.iter().zip(old).position(differs) else {
                continue;
            };
            let right = new.iter().zip(old).rposition(differs).unwrap_or(left) + 1;
            let known = area.get_or_insert(Area {
                left,
                top: y,
                right,
                bottom: y + 1,
            });
            known.left = known.left.min(left);
            known.right = known.right.max(right);
            known.bottom = y + 1;
        }
        area
    }

    /// `area` の中の変わった画素を、減色して1枚にする。
    fn paint(&mut self, pixels: &[Bgra], area: Area) -> Frame<'static> {
        let is_first = self.shown.is_empty();
        if is_first {
            self.shown = pixels.to_vec();
        }
        let (width, height) = (area.right - area.left, area.bottom - area.top);
        let mut fresh = Vec::new();
        let mut is_fresh = Vec::with_capacity(width * height);
        for y in area.top..area.bottom {
            let row = y * self.width + area.left..y * self.width + area.right;
            for (new, old) in pixels[row.clone()].iter().zip(&mut self.shown[row]) {
                let changes = is_first || !is_same(*new, *old);
                if changes {
                    *old = *new;
                    fresh.push([new[2], new[1], new[0], 255]);
                }
                is_fresh.push(changes);
            }
        }

        let mut palette = Palette::new(fresh.as_flattened());
        let mut indices = fresh.into_iter().map(|color| palette.index(color));
        let buffer: Vec<u8> = is_fresh
            .into_iter()
            .map(|is_fresh| if is_fresh { indices.next() } else { None }.unwrap_or(TRANSPARENT))
            .collect();
        // 大きさは `new` で u16 に収まることを確かめてある。
        let side = |value: usize| u16::try_from(value).unwrap_or(u16::MAX);
        Frame {
            dispose: DisposalMethod::Keep,
            transparent: Some(TRANSPARENT),
            left: side(area.left),
            top: side(area.top),
            width: side(width),
            height: side(height),
            palette: Some(palette.colors()),
            buffer: Cow::Owned(buffer),
            ..Frame::default()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Area {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
}

/// 選んだ色と、近い色を引いた結果の控え。同じ色が何度も出るので、引き直さない。
struct Palette {
    quant: NeuQuant,
    known: Vec<Option<u8>>,
}

impl Palette {
    fn new(rgba: &[u8]) -> Self {
        let sampling = (rgba.len() / 4 / SAMPLES).clamp(1, MOST_SAMPLING);
        Self {
            quant: NeuQuant::new(i32::try_from(sampling).unwrap_or(1), COLORS, rgba),
            known: vec![None; 1 << 18],
        }
    }

    #[allow(clippy::cast_possible_truncation)]
    fn index(&mut self, color: [u8; 4]) -> u8 {
        let [red, green, blue, _] = color.map(|value| usize::from(value >> 2));
        *self.known[red << 12 | green << 6 | blue]
            .get_or_insert_with(|| self.quant.index_of(&color) as u8)
    }

    fn colors(&self) -> Vec<u8> {
        let mut colors = self.quant.color_map_rgb();
        colors.resize(256 * 3, 0);
        colors
    }
}

fn is_same(one: Bgra, other: Bgra) -> bool {
    (0..3).all(|at| one[at].abs_diff(other[at]) <= TOLERANCE)
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn hundredths(seconds: f64) -> u64 {
    (seconds * 100.0).round() as u64
}

fn text(error: gif::EncodingError) -> String {
    match error {
        gif::EncodingError::Io(error) => error.to_string(),
        error => error.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (u32, u32) = (40, 20);

    fn picture(paint: impl Fn(usize, usize) -> [u8; 3]) -> Vec<u8> {
        (0..20)
            .flat_map(|y| (0..40).map(move |x| (x, y)))
            .flat_map(|(x, y)| {
                let [red, green, blue] = paint(x, y);
                [blue, green, red, 255]
            })
            .collect()
    }

    /// 場所と大きさ、出しておく長さ
    type Written = ([u16; 4], u16);

    /// 書いた GIF を読み、1枚ごとの場所、大きさ、長さと、重ねた後の画面を返す。
    fn play(pictures: &[(Vec<u8>, f64)], end: f64) -> (Vec<Written>, Vec<[u8; 3]>) {
        let mut file = Vec::new();
        let mut encoder = Encoder::new(&mut file, SIZE).unwrap();
        for (pixels, seconds) in pictures {
            encoder.push(pixels, *seconds).unwrap();
        }
        encoder.finish(end).unwrap();

        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let mut decoder = options.read_info(&file[..]).unwrap();
        let mut screen = vec![[0; 3]; 40 * 20];
        let mut frames = Vec::new();
        while let Some(frame) = decoder.read_next_frame().unwrap() {
            frames.push((
                [frame.left, frame.top, frame.width, frame.height],
                frame.delay,
            ));
            for (at, color) in frame.buffer.as_chunks::<4>().0.iter().enumerate() {
                let (width, left) = (usize::from(frame.width), usize::from(frame.left));
                let (x, y) = (left + at % width, usize::from(frame.top) + at / width);
                if color[3] > 0 {
                    screen[y * 40 + x] = [color[0], color[1], color[2]];
                }
            }
        }
        (frames, screen)
    }

    fn is_near(one: [u8; 3], other: [u8; 3]) -> bool {
        one.iter()
            .zip(other)
            .all(|(one, other)| one.abs_diff(other) <= 8)
    }

    #[test]
    fn only_the_changed_part_is_written() {
        let still = picture(|_, _| [240, 240, 240]);
        let moved = picture(|x, y| {
            if (10..14).contains(&x) && (5..8).contains(&y) {
                [200, 20, 30]
            } else {
                [240, 240, 240]
            }
        });
        let (frames, screen) = play(&[(still, 0.0), (moved, 0.5)], 1.25);

        assert_eq!(frames, [([0, 0, 40, 20], 50), ([10, 5, 4, 3], 75)]);
        assert!(
            is_near(screen[6 * 40 + 11], [200, 20, 30]),
            "{:?}",
            screen[6 * 40 + 11]
        );
        assert!(is_near(screen[0], [240, 240, 240]), "{:?}", screen[0]);
    }

    /// 変わった画素が少ないと、色を選ぶ見本も少ない。
    #[test]
    fn small_changes_keep_their_colors() {
        const COLORS: [[u8; 3]; 6] = [
            [220, 30, 30],
            [240, 200, 20],
            [30, 160, 60],
            [20, 90, 220],
            [250, 250, 250],
            [20, 20, 20],
        ];
        let still = picture(|_, _| [128, 128, 128]);
        for (side, colors) in [(3, 1), (8, 6), (12, 6)] {
            let color = |x: usize, y: usize| COLORS[(x / 2 + y / 2) % colors];
            let moved = picture(|x, y| {
                if x < side && y < side {
                    color(x, y)
                } else {
                    [128, 128, 128]
                }
            });
            let (_, screen) = play(&[(still.clone(), 0.0), (moved, 0.5)], 1.0);
            for (x, y) in (0..side).flat_map(|y| (0..side).map(move |x| (x, y))) {
                let shown = screen[y * 40 + x];
                assert!(is_near(shown, color(x, y)), "{side} {x},{y} {shown:?}");
            }
        }
    }

    #[test]
    fn a_still_picture_becomes_one_long_frame() {
        let still = picture(|x, _| [u8::try_from(x).unwrap() * 6, 100, 50]);
        let noisy = picture(|x, _| [u8::try_from(x).unwrap() * 6 + 3, 98, 55]);
        let (frames, _) = play(&[(still, 0.0), (noisy, 0.5)], 3.0);

        assert_eq!(frames, [([0, 0, 40, 20], 300)]);
    }

    /// 丸めた長さを足していくと、長い録画ほど遅れる。
    #[test]
    fn rounding_does_not_add_up() {
        let pictures: Vec<_> = (0..60_u8)
            .map(|at| {
                (
                    picture(|_, _| [at * 4, 0, 0].map(|v: u8| v.wrapping_mul(3))),
                    f64::from(at) / 60.0 * 4.0,
                )
            })
            .collect();
        let (frames, _) = play(&pictures, 4.0);

        assert_eq!(
            frames
                .iter()
                .map(|(_, delay)| u32::from(*delay))
                .sum::<u32>(),
            400
        );
    }

    /// 少しずつ変わる画面で、変化を見逃したまま離れていかない。
    #[test]
    fn slow_changes_are_not_lost() {
        let pictures: Vec<_> = (0..100_u8)
            .map(|at| (picture(|_, _| [at * 2, 0, 0]), f64::from(at) * 0.1))
            .collect();
        let (_, screen) = play(&pictures, 10.0);

        assert!(
            screen[0][0].abs_diff(198) <= TOLERANCE + 8,
            "{:?}",
            screen[0]
        );
    }
}
