//! 撮った MP4 を GIF にする。

mod encode;
pub(crate) mod play;

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use crate::video::Video;

/// `size` の大きさの GIF を作る。`progress` には、0 から 1 までの進み具合を渡す。
///
/// # Errors
/// 動画を読めないとき、または `file` に書けないとき。
pub fn convert(
    video: &Path,
    size: (u32, u32),
    file: &Path,
    progress: impl Fn(f64),
) -> Result<(), String> {
    let mut video = Video::open(video, |_| size)?;
    let output = File::create_new(file).map_err(|error| error.to_string())?;
    let mut gif = encode::Encoder::new(BufWriter::new(output), size)?;
    while let Some(picture) = video.next()? {
        gif.push(&picture.pixels, picture.seconds)?;
        progress((picture.seconds / video.seconds).clamp(0.0, 1.0));
    }
    gif.finish(video.seconds)
}
