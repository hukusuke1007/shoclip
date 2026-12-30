//! 動画を MP4 に書く。中身は、特許料がかからず、多くのブラウザーが再生できる VP9 にする。

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use gstreamer::prelude::*;
use gstreamer::{Buffer, ClockTime, MessageType, MessageView, Pipeline, State};
use gstreamer_app::AppSrc;
use shoclip_core::trouble::Trouble;

use crate::picture::{CAPS, failed};
use crate::pixels::Image;
use crate::source::ready;

/// 1ピクセルの1フレームに使う量の目安（ビット）。画面の録画はほとんど動かないので、実際はずっと小さくなる。
const BITS_PER_PIXEL: f64 = 0.1;
/// 途中から再生できる画像を入れる間隔（秒）。
const KEY_EVERY: u32 = 2;
/// 書き終わりを待つ長さ。
const FINISH_LIMIT: ClockTime = ClockTime::from_seconds(60);

pub(crate) struct Movie {
    pipeline: Pipeline,
    source: AppSrc,
    file: PathBuf,
    /// 1枚の長さ
    step: Duration,
}

/// 目次をファイルの前に置くために、中身を先に書いておく所。
fn body_of(file: &Path) -> PathBuf {
    file.with_extension("body")
}

impl Movie {
    pub fn new(file: &Path, (width, height): (u32, u32), rate: u32) -> Result<Self, Trouble> {
        ready()?;
        let bits = f64::from(width) * f64::from(height) * f64::from(rate) * BITS_PER_PIXEL;
        // `vp9enc` は、MP4 にするのに要る色の細かさを伝えない。
        let text = format!(
            "appsrc name=source format=time block=true max-buffers=2 max-bytes=0 \
               caps={CAPS},width={width},height={height},framerate={rate}/1 \
             ! videoconvert n-threads=4 ! video/x-raw,format=I420,colorimetry=bt709 \
             ! vp9enc deadline=1 cpu-used=8 threads=4 row-mt=true tile-columns=2 lag-in-frames=0 \
               end-usage=vbr target-bitrate={bits:.0} keyframe-max-dist={} \
             ! capssetter caps=video/x-vp9,chroma-format=(string)4:2:0,\
bit-depth-luma=(uint)8,bit-depth-chroma=(uint)8 \
             ! mp4mux name=mux faststart=true ! filesink name=file",
            rate * KEY_EVERY,
        );
        let pipeline = gstreamer::parse::launch(&text)
            .map_err(failed)?
            .downcast::<Pipeline>()
            .map_err(|_| Trouble::Unsupported)?;
        let find = |name| pipeline.by_name(name).ok_or(Trouble::Unsupported);
        find("file")?.set_property("location", file);
        // 決めなければ /tmp に書く。長い録画では、あふれることがある。
        find("mux")?.set_property("faststart-file", body_of(file));
        let source = find("source")?
            .downcast::<AppSrc>()
            .map_err(|_| Trouble::Unsupported)?;
        let movie = Self {
            pipeline,
            source,
            file: file.to_owned(),
            step: Duration::from_secs(1) / rate.max(1),
        };
        let started = movie.pipeline.set_state(State::Playing);
        started.map_err(|_| Trouble::NotWritten)?;
        Ok(movie)
    }

    /// `at` に出す1枚を書く。時刻は、前に渡したものより後にする。
    pub fn put(&self, image: Image, at: Duration) -> Result<(), Trouble> {
        let mut buffer = Buffer::from_mut_slice(image.pixels);
        if let Some(buffer) = buffer.get_mut() {
            buffer.set_pts(ClockTime::try_from(at).ok());
            buffer.set_duration(ClockTime::try_from(self.step).ok());
        }
        self.source.push_buffer(buffer).map_err(|_| self.why())?;
        Ok(())
    }

    /// 最後の1枚までを書いて閉じる。
    pub fn finish(self) -> Result<(), Trouble> {
        let _ = self.source.end_of_stream();
        let ended = self.pipeline.bus().and_then(|bus| {
            bus.timed_pop_filtered(FINISH_LIMIT, &[MessageType::Eos, MessageType::Error])
        });
        let is_done = ended.is_some_and(|ended| match ended.view() {
            MessageView::Eos(_) => true,
            other => {
                eprintln!("動画を書き終えられませんでした: {other:?}");
                false
            }
        });
        if is_done {
            Ok(())
        } else {
            Err(Trouble::NotWritten)
        }
    }

    fn why(&self) -> Trouble {
        let bus = self.pipeline.bus();
        if let Some(error) = bus.and_then(|bus| bus.pop_filtered(&[MessageType::Error])) {
            eprintln!("動画を書けませんでした: {:?}", error.view());
        }
        Trouble::NotWritten
    }

    /// 書きかけのまま捨てる。
    pub fn discard(self) {
        let file = self.file.clone();
        drop(self);
        let _ = fs::remove_file(file);
    }
}

impl Drop for Movie {
    fn drop(&mut self) {
        let _ = self.pipeline.set_state(State::Null);
        let _ = fs::remove_file(body_of(&self.file));
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::film::Film;
    use crate::pixels::tests::plain;

    /// 1色の動画。
    pub(crate) fn movie(file: &Path, (width, height): (u32, u32), color: [u8; 3], frames: u32) {
        let movie = Movie::new(file, (width, height), 30).unwrap();
        for frame in 0..frames {
            let image = plain(width as usize, height as usize, color);
            movie
                .put(image, Duration::from_secs(1) / 30 * frame)
                .unwrap();
        }
        movie.finish().unwrap();
    }

    #[test]
    fn a_movie_with_uneven_frames_keeps_its_times_and_colors() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("録画 1.mp4");
        let movie = Movie::new(&file, (320, 200), 30).unwrap();
        let colors = [[220, 30, 20], [20, 160, 60], [30, 60, 230], [255, 255, 255]];
        let times = [0, 500, 600, 1400].map(Duration::from_millis);
        for (color, at) in colors.into_iter().zip(times) {
            movie.put(plain(320, 200, color), at).unwrap();
        }
        movie.finish().unwrap();
        // 途中のファイルは残さない。
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);

        let film = Film::open(&file).unwrap();
        assert!((film.seconds - 1.433).abs() < 0.01, "{}", film.seconds);
        let is_like = |image: &Image, color: [u8; 3]| {
            let [b, g, r, _] = image.pixels.as_chunks::<4>().0[image.pixels.len() / 8];
            let near = |(one, other): (u8, u8)| one.abs_diff(other) < 12;
            [r, g, b].into_iter().zip(color).all(near)
        };
        for (color, at) in colors.into_iter().zip(times) {
            let picture = film.next().unwrap().unwrap();
            assert!((picture.seconds() - at.as_secs_f64()).abs() < 0.001);
            assert!(is_like(&picture.image().unwrap(), color), "{color:?}");
        }
        assert!(film.next().unwrap().is_none());

        for (seconds, color) in [(0.0, colors[0]), (0.55, colors[1]), (0.6, colors[2])] {
            let image = film.at(seconds).unwrap().unwrap();
            assert!(is_like(&image, color), "{seconds}");
        }
    }

    #[test]
    fn a_discarded_movie_leaves_nothing() {
        let root = tempfile::tempdir().unwrap();
        let movie = Movie::new(&root.path().join("a.mp4"), (320, 200), 30).unwrap();
        movie
            .put(plain(320, 200, [1, 2, 3]), Duration::ZERO)
            .unwrap();
        movie.discard();
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 0);
        assert!(Movie::new(&root.path().join("ない/a.mp4"), (320, 200), 30).is_err());
    }
}
