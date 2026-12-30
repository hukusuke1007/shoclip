//! 途中で範囲の大きさを変えた録画を、1つの動画にまとめる。
//!
//! どの範囲も入る大きさの黒い面を用意し、それぞれの画像を、画面の上での位置に合わせて置く。

use std::path::Path;
use std::ptr::NonNull;
use std::sync::mpsc::channel;
use std::thread;
use std::time::{Duration, Instant};

use block2::RcBlock;
use objc2::rc::autoreleasepool;
use objc2_av_foundation::AVAssetWriterStatus;
use objc2_core_foundation::CFRetained;
use objc2_core_media::CMTime;
use objc2_core_video::{
    CVBuffer, CVImageBuffer, CVPixelBufferGetBaseAddressOfPlane,
    CVPixelBufferGetBytesPerRowOfPlane, CVPixelBufferGetHeightOfPlane,
    CVPixelBufferGetWidthOfPlane, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
    CVPixelBufferPool, CVPixelBufferUnlockBaseAddress, kCVReturnSuccess,
};
use shoclip_core::geometry::{Patch, Rect, joined};
use shoclip_core::trouble::Trouble;

use crate::capture::{Take, describe};
use crate::video::Video;
use crate::writer::Writer;

/// 書き込みが進まないときに、あきらめるまでの長さ。
const LIMIT: Duration = Duration::from_secs(60);
const TICKS: i32 = 60_000;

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
    // 書く側を手放すまで、AVFoundation の一時ファイルが残る。
    autoreleasepool(|_| write(take, of, file, progress))
}

fn write(
    take: &Take,
    (scale, rate): (f64, u32),
    file: &Path,
    progress: impl Fn(f64),
) -> Result<Rect, Trouble> {
    let places: Vec<_> = take.parts.iter().map(|part| part.place).collect();
    let (all, patches) = joined(&places, scale);
    let writer = Writer::new(file, (all.width, all.height), rate, false)?;
    // SAFETY: 書き始めたばかりで、まだ閉じていない。
    unsafe { writer.writer.startSessionAtSourceTime(time(0.0)) };
    let mut last = -1.0;
    for (at, (part, patch)) in take.parts.iter().zip(patches).enumerate() {
        let end = take.parts.get(at + 1).map_or(f64::MAX, |next| next.began);
        let size = (patch.width, patch.height);
        let mut video = Video::open_as_taken(&part.file, size).map_err(Trouble::Os)?;
        while let Some(at) = autoreleasepool(|_| {
            let Some((image, at)) = video.next_image().map_err(Trouble::Os)? else {
                return Ok(None);
            };
            let at = part.began + at;
            // 時刻が重なると書けない。続きの1枚目を先にする。
            if at > last && at < end {
                append(&writer, &image, patch, at)?;
                last = at;
            }
            Ok::<_, Trouble>(Some(at))
        })? {
            progress((at / take.seconds).clamp(0.0, 1.0));
        }
    }
    finish(&writer, take.seconds.max(last))?;
    Ok(all.source)
}

fn time(seconds: f64) -> CMTime {
    // SAFETY: 値だけの計算。
    unsafe { CMTime::with_seconds(seconds, TICKS) }
}

/// `image` を `patch` に置いた1枚を書く。
fn append(writer: &Writer, image: &CVImageBuffer, patch: Patch, at: f64) -> Result<(), Trouble> {
    let lost = || {
        // SAFETY: 失敗の理由を読むだけ。
        describe(unsafe { writer.writer.error() }.as_deref())
    };
    wait(|| {
        // SAFETY: 書き始めた後で、まだ閉じていない。
        unsafe {
            writer.input.isReadyForMoreMediaData()
                || writer.writer.status() != AVAssetWriterStatus::Writing
        }
    })?;
    // SAFETY: 書き始めた後なので、画像の入れ物がある。時刻は進む一方。
    unsafe {
        let pool = writer.adaptor.pixelBufferPool().ok_or_else(lost)?;
        let canvas = fresh(&pool).ok_or(Trouble::NotWritten)?;
        put(image, &canvas, patch).ok_or(Trouble::NotWritten)?;
        if writer
            .adaptor
            .appendPixelBuffer_withPresentationTime(&canvas, time(at))
        {
            Ok(())
        } else {
            Err(lost())
        }
    }
}

fn finish(writer: &Writer, seconds: f64) -> Result<(), Trouble> {
    let Writer { writer, input, .. } = writer;
    // SAFETY: 書き始めた後で、まだ閉じていない。
    unsafe {
        input.markAsFinished();
        writer.endSessionAtSourceTime(time(seconds));
        let (done, finished) = channel();
        let tell = RcBlock::new(move || {
            let _ = done.send(());
        });
        writer.finishWritingWithCompletionHandler(&tell);
        finished
            .recv_timeout(LIMIT)
            .map_err(|_| Trouble::NotWritten)?;
        if writer.status() == AVAssetWriterStatus::Completed {
            Ok(())
        } else {
            Err(describe(writer.error().as_deref()))
        }
    }
}

fn wait(is_ready: impl Fn() -> bool) -> Result<(), Trouble> {
    let began = Instant::now();
    while !is_ready() {
        if began.elapsed() > LIMIT {
            return Err(Trouble::NotWritten);
        }
        thread::sleep(Duration::from_millis(1));
    }
    Ok(())
}

fn fresh(pool: &CVPixelBufferPool) -> Option<CFRetained<CVImageBuffer>> {
    let mut made = std::ptr::null_mut();
    // SAFETY: `made` は、呼んでいる間は有効。
    let status =
        unsafe { CVPixelBufferPool::create_pixel_buffer(None, pool, NonNull::from(&mut made)) };
    let made = NonNull::new(made).filter(|_| status == kCVReturnSuccess)?;
    // SAFETY: 作ったばかりで、持ち主は自分だけ。
    Some(unsafe { CFRetained::from_raw(made) })
}

/// `canvas` を黒く塗り、`patch` に `image` を写す。どちらも、明るさの面と、縦横が半分の色の面を持つ。
fn put(image: &CVImageBuffer, canvas: &CVImageBuffer, patch: Patch) -> Option<()> {
    CVBuffer::propagate_attachments(image, canvas);
    let from = Locked::new(image, CVPixelBufferLockFlags::ReadOnly)?;
    let to = Locked::new(canvas, CVPixelBufferLockFlags::empty())?;
    // 面の番号、黒の値、1画素のバイト数、面の縮み
    for (at, black, bytes, shrink) in [(0, 16, 1, 1), (1, 128, 2, 2)] {
        let (from, to) = (from.plane(at, bytes)?, to.plane(at, bytes)?);
        let part = |side: u32| side as usize / shrink;
        let (left, top) = (part(patch.x) * bytes, part(patch.y));
        let (wide, tall) = (part(patch.width) * bytes, part(patch.height));
        let fits = wide <= from.wide
            && tall <= from.tall
            && left + wide <= to.wide
            && top + tall <= to.tall;
        if !fits {
            return None;
        }
        // SAFETY: どの行も、上で確かめた面の中に収まる。2つの画像は別のもの。
        unsafe {
            for row in 0..to.tall {
                to.first.add(row * to.stride).write_bytes(black, to.wide);
            }
            for row in 0..tall {
                let line = to.first.add((top + row) * to.stride + left);
                line.copy_from_nonoverlapping(from.first.add(row * from.stride), wide);
            }
        }
    }
    Some(())
}

/// 中身を読み書きできるように、固定した画像。
struct Locked<'a>(&'a CVImageBuffer, CVPixelBufferLockFlags);

struct Plane {
    first: *mut u8,
    /// 次の行までのバイト数
    stride: usize,
    /// 1行のバイト数
    wide: usize,
    /// 行の数
    tall: usize,
}

impl<'a> Locked<'a> {
    fn new(image: &'a CVImageBuffer, flags: CVPixelBufferLockFlags) -> Option<Self> {
        // SAFETY: 片付けるときに、同じ指定で外す。
        let status = unsafe { CVPixelBufferLockBaseAddress(image, flags) };
        (status == kCVReturnSuccess).then_some(Self(image, flags))
    }

    fn plane(&self, at: usize, bytes: usize) -> Option<Plane> {
        let first = CVPixelBufferGetBaseAddressOfPlane(self.0, at).cast::<u8>();
        let plane = Plane {
            first,
            stride: CVPixelBufferGetBytesPerRowOfPlane(self.0, at),
            wide: CVPixelBufferGetWidthOfPlane(self.0, at) * bytes,
            tall: CVPixelBufferGetHeightOfPlane(self.0, at),
        };
        (!first.is_null() && plane.wide <= plane.stride).then_some(plane)
    }
}

impl Drop for Locked<'_> {
    fn drop(&mut self) {
        // SAFETY: `new` で固定したもの。
        unsafe { CVPixelBufferUnlockBaseAddress(self.0, self.1) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::Part;

    /// `gray` の1色の動画を作る。
    fn clip(file: &Path, size: (u32, u32), gray: u8, times: &[f64]) {
        let writer = Writer::new(file, size, 30, false).unwrap();
        // SAFETY: 作ったばかりの画像に、面の大きさの分だけ書く。
        unsafe {
            writer.writer.startSessionAtSourceTime(time(0.0));
            let image = fresh(&writer.adaptor.pixelBufferPool().unwrap()).unwrap();
            let locked = Locked::new(&image, CVPixelBufferLockFlags::empty()).unwrap();
            for (at, value) in [(0, gray), (1, 128)] {
                let plane = locked.plane(at, at + 1).unwrap();
                plane.first.write_bytes(value, plane.stride * plane.tall);
            }
            drop(locked);
            let (width, height) = size;
            let all = Patch {
                x: 0,
                y: 0,
                width,
                height,
            };
            for at in times {
                append(&writer, &image, all, *at).unwrap();
            }
        }
        finish(&writer, times.last().unwrap() + 0.5).unwrap();
    }

    #[test]
    fn a_recording_that_grew_becomes_one_video() {
        let root = tempfile::tempdir().unwrap();
        let file = |name: &str| root.path().join(name);
        clip(&file("1.mp4"), (200, 100), 200, &[0.0, 0.5, 1.0]);
        clip(&file("1.1.mp4"), (400, 200), 90, &[0.0, 0.5]);
        let part = |name, place, began| Part {
            file: file(name),
            place,
            began,
        };
        let take = Take {
            seconds: 2.0,
            parts: vec![
                part("1.mp4", Rect::new(0.0, 0.0, 100.0, 50.0), 0.0),
                part("1.1.mp4", Rect::new(-100.0, 0.0, 200.0, 100.0), 1.0),
            ],
        };

        let whole = file("1.whole.mp4");
        let region = join(&take, (2.0, 30), &whole, |_| ()).unwrap();
        assert_eq!(region, Rect::new(-100.0, 0.0, 200.0, 100.0));

        let mut video = Video::open(&whole, |(width, height)| {
            assert_eq!((width, height), (400.0, 200.0));
            (400, 200)
        })
        .unwrap();
        assert!((video.seconds - 2.0).abs() < 0.01);
        let mut seen = Vec::new();
        while let Some(picture) = video.next().unwrap() {
            // 小さい間は、右上だけに絵がある。
            let bright = |x: usize, y: usize| picture.pixels[(y * 400 + x) * 4] > 40;
            seen.push((
                (picture.seconds * 10.0).round() / 10.0,
                [bright(300, 50), bright(100, 50), bright(300, 150)],
            ));
        }
        assert_eq!(
            seen,
            [
                (0.0, [true, false, false]),
                (0.5, [true, false, false]),
                (1.0, [true, true, true]),
                (1.5, [true, true, true]),
            ]
        );
    }
}
