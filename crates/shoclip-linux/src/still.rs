//! 画面の範囲を、1枚の画像にする。

use std::path::Path;

use gtk::gdk_pixbuf::{Colorspace, Pixbuf};
use gtk::glib::Bytes;
use shoclip_core::geometry::{Frame, Rect};
use shoclip_core::settings::ImageFormat;
use shoclip_core::trouble::Trouble;

use crate::cast::Cursor;
use crate::monitors;
use crate::pixels::Image;
use crate::source::Source;
use crate::thumbnail::Thumbnail;

/// JPEG の画質。小さな文字の周りのにじみが、気にならない値にする。
const QUALITY: &str = "90";

/// 撮って、`file` の拡張子の形式で書き、縮小画像を返す。返事を待つので、画面のスレッドから呼ばない。
///
/// # Errors
/// 撮れないか、書けないとき。
pub fn take(display: u32, frame: Frame, file: &Path) -> Result<Option<Thumbnail>, Trouble> {
    let source = Source::open(display, Cursor::Hidden)?;
    let picture = source.first()?;
    let (width, height) = (frame.width as usize, frame.height as usize);
    let image = source.show(&picture, frame.source, |found| found.scaled(width, height))?;
    drop(picture);
    drop(source);
    if !save(&image, file) {
        return Err(Trouble::NotWritten);
    }
    Ok(Some(Thumbnail::still(image)))
}

/// 画面の、1ポイントのピクセル数。
///
/// # Errors
/// `display` がないとき。
pub fn scale(display: u32) -> Result<f64, Trouble> {
    let monitor = monitors::find(display).ok_or(Trouble::NoScreen)?;
    Ok(monitor.scale)
}

/// 窓だけを撮ることは、Wayland ではできない。
///
/// # Errors
/// いつも。
pub const fn take_window(_: u32, _: Option<Rect>, _: &Path) -> Result<(), Trouble> {
    Err(Trouble::Unsupported)
}

/// `file` の拡張子の形式で書く。書けたら `true` を返す。
pub(crate) fn save(image: &Image, file: &Path) -> bool {
    let Some(format) = ImageFormat::of(file) else {
        return false;
    };
    let (name, options): (_, &[_]) = match format {
        ImageFormat::Png => ("png", &[]),
        ImageFormat::Jpeg => ("jpeg", &[("quality", QUALITY)]),
    };
    let Some(pixbuf) = pixbuf(image) else {
        return false;
    };
    match pixbuf.savev(file, name, options) {
        Ok(()) => true,
        Err(error) => {
            eprintln!("画像を書けませんでした: {error}");
            false
        }
    }
}

fn pixbuf(image: &Image) -> Option<Pixbuf> {
    let (width, height) = image.size();
    let pixels = image.pixels.as_chunks::<4>().0;
    let rgb: Vec<u8> = pixels.iter().flat_map(|&[b, g, r, _]| [r, g, b]).collect();
    let side = |length: usize| i32::try_from(length).ok();
    Some(Pixbuf::from_bytes(
        &Bytes::from_owned(rgb),
        Colorspace::Rgb,
        false,
        8,
        side(width)?,
        side(height)?,
        side(width * 3)?,
    ))
}

/// 画像のファイルを読む。
pub(crate) fn load(file: &Path) -> Option<Image> {
    let pixbuf = Pixbuf::from_file(file).ok()?;
    let side = |length: i32| usize::try_from(length).ok();
    let (width, height) = (side(pixbuf.width())?, side(pixbuf.height())?);
    let (stride, bytes) = (side(pixbuf.rowstride())?, side(pixbuf.n_channels())?);
    let data = pixbuf.read_pixel_bytes();
    let mut pixels = Vec::with_capacity(width * height * 4);
    for row in data.chunks(stride).take(height) {
        for pixel in row.get(..width * bytes)?.chunks_exact(bytes) {
            pixels.extend([pixel[2], pixel[1], pixel[0], 255]);
        }
    }
    Some(Image {
        pixels,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixels::tests::plain;

    #[test]
    fn an_image_is_written_in_the_format_of_its_name() {
        let root = tempfile::tempdir().unwrap();
        let image = plain(9, 4, [200, 30, 10]);
        for (name, start) in [("a.png", b"\x89PNG".as_slice()), ("a.jpg", b"\xff\xd8\xff")] {
            let file = root.path().join(name);
            assert!(save(&image, &file));
            assert!(std::fs::read(&file).unwrap().starts_with(start), "{name}");
        }
        assert!(load(&root.path().join("a.png")).unwrap() == image);
        assert!(!save(&image, &root.path().join("a.mp4")));
        assert!(!save(&image, &root.path().join("ない/a.png")));
    }
}
