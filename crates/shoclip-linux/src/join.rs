//! 途中で範囲の大きさを変えた録画を、1つの動画にまとめる。
//!
//! どの範囲も入る大きさの黒い面を用意し、それぞれの画像を、画面の上での位置に合わせて置く。

use std::path::Path;
use std::time::Duration;

use shoclip_core::geometry::{Rect, joined};
use shoclip_core::trouble::Trouble;

use crate::capture::Take;
use crate::film::Film;
use crate::movie::Movie;
use crate::pixels::Image;

/// `take` のすべてを `file` にまとめ、全体の範囲（ポイント）を返す。`of` は、1ポイントのピクセル数と、1秒の
/// コマ数。`progress` には 0 から 1 を渡す。
///
/// # Errors
/// 動画を読めないとき、または `file` に書けないとき。元のファイルは残る。
pub fn join(
    take: &Take,
    of: (f64, u32),
    file: &Path,
    progress: impl Fn(f64),
) -> Result<Rect, Trouble> {
    let (scale, rate) = of;
    let places: Vec<_> = take.parts.iter().map(|part| part.place).collect();
    let (all, patches) = joined(&places, scale);
    let size = (all.width, all.height);
    let movie = Movie::new(file, size, rate)?;
    let mut last = None;
    for (at, (part, patch)) in take.parts.iter().zip(patches).enumerate() {
        let end = take.parts.get(at + 1).map_or(f64::MAX, |next| next.began);
        let film = Film::open(&part.file)?;
        while let Some(picture) = film.next()? {
            let at = part.began + picture.seconds();
            // 時刻が重なると書けない。続きの1枚目を先にする。
            if last.is_some_and(|last| at <= last) || at >= end {
                continue;
            }
            let mut canvas = Image::black(size.0 as usize, size.1 as usize);
            picture.show(|view| {
                let small = view.scaled(patch.width as usize, patch.height as usize);
                canvas.put(small.view(), patch.x as usize, patch.y as usize);
            })?;
            movie.put(canvas, Duration::from_secs_f64(at))?;
            last = Some(at);
            progress((at / take.seconds).clamp(0.0, 1.0));
        }
    }
    movie.finish()?;
    Ok(all.source)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::Part;
    use crate::movie::tests::movie;

    #[test]
    fn parts_of_different_sizes_become_one_movie() {
        let root = tempfile::tempdir().unwrap();
        let files = ["a.mp4", "a.1.mp4"].map(|name| root.path().join(name));
        movie(&files[0], (320, 200), [200, 20, 20], 15);
        movie(&files[1], (400, 200), [20, 20, 200], 15);
        let part = |at: usize, place, began| Part {
            file: files[at].clone(),
            place,
            began,
        };
        let take = Take {
            seconds: 1.0,
            parts: vec![
                part(0, Rect::new(0.0, 0.0, 160.0, 100.0), 0.0),
                part(1, Rect::new(-40.0, 0.0, 200.0, 100.0), 0.5),
            ],
        };
        let whole = root.path().join("whole.mp4");
        let region = join(&take, (2.0, 30), &whole, |_| ()).unwrap();
        assert_eq!((region.width, region.height), (200.0, 100.0));

        let film = Film::open(&whole).unwrap();
        assert!((film.seconds - 1.0).abs() < 0.01, "{}", film.seconds);
        let color = |image: &Image, x: usize| {
            let [b, g, r, _] = image.pixels.as_chunks::<4>().0[100 * image.width + x];
            [r, g, b]
        };
        // 前半は、左の 40 ポイントが黒い。後半は、すべてが青い。
        let first = film.at(0.2).unwrap().unwrap();
        assert_eq!(first.size(), (400, 200));
        assert!(color(&first, 40)[0] < 20 && color(&first, 200)[0] > 180);
        let second = film.at(0.8).unwrap().unwrap();
        assert!(color(&second, 40)[2] > 180);
    }
}
