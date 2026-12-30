//! AI エージェントに渡す、代表のコマを並べた画像。多くのエージェントは、動画の中身を見られない。

use std::path::{Path, PathBuf};

use objc2::AnyThread;
use objc2::rc::{Retained, autoreleasepool};
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSColor, NSDeviceRGBColorSpace, NSFont,
    NSFontAttributeName, NSForegroundColorAttributeName, NSGraphicsContext, NSImageInterpolation,
    NSRectFill, NSStringDrawing,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{NSDictionary, NSString};
use shoclip_core::moments::{Step, moments};
use shoclip_core::sheet::{GAP, LINE, MOST_SHEETS, PER_SHEET, layout};

use crate::gif::play::Player;
use crate::thumbnail::frame_at;
use crate::video::{Picture, Video};

/// 変化を見るときの幅。小さな文字の変化も残り、比べるのが速い。
const SMALL: f64 = 320.0;
/// 各色の差がこれを超えたら、変わったとみなす。
const TOLERANCE: u8 = 12;

/// `clip` のコマを並べた画像を、`folder` に作る。`name` は、ファイル名と見出しに使う。
///
/// # Errors
/// 動画を読めないとき、または `folder` に書けないとき。
pub fn draw(clip: &Path, folder: &Path, name: &str) -> Result<Vec<PathBuf>, String> {
    let is_gif = clip.extension().is_some_and(|kind| kind == "gif");
    let (pictures, seconds) = if is_gif {
        from_gif(clip)?
    } else {
        from_video(clip)?
    };
    let sheets = pictures.len().div_ceil(PER_SHEET);
    pictures
        .chunks(PER_SHEET)
        .enumerate()
        .map(|(at, pictures)| {
            let part = if sheets > 1 {
                format!("（{}/{sheets}）", at + 1)
            } else {
                String::new()
            };
            let title = format!("{name}  全体 {seconds:.1} 秒。左上から時刻の順{part}");
            let file = folder.join(format!("{name} frames {}.png", at + 1));
            autoreleasepool(|_| sheet(pictures, at * PER_SHEET + 1, &title, &file))?;
            Ok(file)
        })
        .collect()
}

struct Moment {
    image: Retained<NSBitmapImageRep>,
    seconds: f64,
}

fn from_video(clip: &Path) -> Result<(Vec<Moment>, f64), String> {
    let mut video = Video::open(clip, |(width, height)| {
        let ratio = (SMALL / width.max(1.0)).min(1.0);
        (even(width * ratio), even(height * ratio))
    })?;
    let mut steps = Steps::default();
    while let Some(picture) = video.next()? {
        steps.add(picture);
    }
    let picked = moments(&steps.found, PER_SHEET * MOST_SHEETS);
    let images = picked.into_iter().filter_map(|at| {
        let seconds = steps.found[at].seconds;
        let image = frame_at(clip, seconds, None)?;
        let image = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &image);
        Some(Moment { image, seconds })
    });
    Ok((images.collect(), video.seconds))
}

fn from_gif(clip: &Path) -> Result<(Vec<Moment>, f64), String> {
    let mut player = Player::open(clip)?;
    let mut steps = Steps::default();
    while let Some(picture) = player.next()? {
        steps.add(picture);
    }
    let seconds = player.seconds();
    let picked = moments(&steps.found, PER_SHEET * MOST_SHEETS);

    let mut player = Player::open(clip)?;
    let mut images = Vec::new();
    let mut at = 0;
    while let Some(picture) = player.next()? {
        if picked.contains(&at) {
            let image = bitmap(&picture, player.size).ok_or("画像を作れませんでした")?;
            images.push(Moment {
                image,
                seconds: picture.seconds,
            });
        }
        at += 1;
    }
    Ok((images, seconds))
}

/// 1枚ずつ前と比べ、画素は覚えておかない。
#[derive(Default)]
struct Steps {
    found: Vec<Step>,
    before: Vec<u8>,
}

impl Steps {
    #[allow(clippy::cast_precision_loss)]
    fn add(&mut self, picture: Picture) {
        let (new, old) = (
            picture.pixels.as_chunks::<4>().0,
            self.before.as_chunks::<4>().0,
        );
        let differs = |(new, old): &(&[u8; 4], &[u8; 4])| {
            new != old && (0..3).any(|at| new[at].abs_diff(old[at]) > TOLERANCE)
        };
        let changed = new.iter().zip(old).filter(differs).count();
        let change = changed as f64 / new.len().max(1) as f64;
        self.found.push(Step {
            seconds: picture.seconds,
            change,
        });
        self.before = picture.pixels;
    }
}

/// `from` は、最初のコマの番号。2枚目の画像では、1枚目の続きから数える。
fn sheet(moments: &[Moment], from: usize, title: &str, file: &Path) -> Result<(), String> {
    let failed = || "コマの画像を作れませんでした".to_string();
    let first = moments.first().ok_or_else(failed)?;
    #[allow(clippy::cast_precision_loss)]
    let side = |value: isize| value as f64;
    let layout = layout(
        moments.len(),
        side(first.image.pixelsWide()),
        side(first.image.pixelsHigh()),
    );
    let (width, height) = layout.size();
    let canvas = empty(width, height).ok_or_else(failed)?;
    let context =
        NSGraphicsContext::graphicsContextWithBitmapImageRep(&canvas).ok_or_else(failed)?;

    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&context));
    context.setImageInterpolation(NSImageInterpolation::High);
    // 下が原点の座標に、上から数えた位置を直す。
    let area = |x: f64, y: f64, width: f64, tall: f64| {
        CGRect::new(CGPoint::new(x, height - y - tall), CGSize::new(width, tall))
    };
    NSColor::colorWithSRGBRed_green_blue_alpha(0.11, 0.11, 0.12, 1.0).set();
    NSRectFill(area(0.0, 0.0, width, height));
    write(title, area(GAP, GAP, width, LINE).origin);
    for (at, moment) in moments.iter().enumerate() {
        let (x, y) = layout.place(at);
        write(
            &format!("{}  {}", from + at, clock(moment.seconds)),
            area(x, y, 0.0, LINE).origin,
        );
        moment
            .image
            .drawInRect(area(x, y + LINE, layout.width, layout.height));
    }
    context.flushGraphics();
    NSGraphicsContext::restoreGraphicsState_class();

    // SAFETY: 追加の設定はない。
    let png = unsafe {
        canvas.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    };
    std::fs::write(file, png.ok_or_else(failed)?.to_vec()).map_err(|error| error.to_string())
}

fn write(text: &str, at: CGPoint) {
    let (font, color) = (NSFont::systemFontOfSize(15.0), NSColor::whiteColor());
    // SAFETY: 値は、キーが求める型に合わせてある。
    unsafe {
        let style = NSDictionary::from_slices(
            &[NSFontAttributeName, NSForegroundColorAttributeName],
            &[font.as_ref(), color.as_ref()],
        );
        NSString::from_str(text)
            .drawAtPoint_withAttributes(CGPoint::new(at.x, at.y + 3.0), Some(&style));
    }
}

fn clock(seconds: f64) -> String {
    let minutes = (seconds / 60.0).floor();
    format!("{minutes}:{:04.1}", (seconds - minutes * 60.0).min(59.9))
}

fn empty(width: f64, height: f64) -> Option<Retained<NSBitmapImageRep>> {
    // SAFETY: 画素を置く場所は、AppKit が用意する。
    unsafe {
        #[allow(clippy::cast_possible_truncation)]
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(), std::ptr::null_mut(), width as isize, height as isize,
            8, 4, true, false, NSDeviceRGBColorSpace, 0, 32,
        )
    }
}

fn bitmap(picture: &Picture, (width, height): (u32, u32)) -> Option<Retained<NSBitmapImageRep>> {
    let image = empty(f64::from(width), f64::from(height))?;
    let stride = usize::try_from(image.bytesPerRow()).ok()?;
    let row = width as usize * 4;
    let first = image.bitmapData();
    if first.is_null() || stride < row {
        return None;
    }
    for (y, pixels) in picture.pixels.chunks_exact(row).enumerate() {
        // SAFETY: `高さ × 1行のバイト数` の中だけに書く。ほかに触る人はまだいない。
        let line = unsafe { std::slice::from_raw_parts_mut(first.add(y * stride), row) };
        for (to, from) in line
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(pixels.as_chunks::<4>().0)
        {
            *to = [from[2], from[1], from[0], 255];
        }
    }
    Some(image)
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn even(side: f64) -> u32 {
    ((side / 2.0).round() as u32).max(1) * 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use gif::{Encoder, Frame};

    /// 0.5 秒ごとに色が変わる GIF。
    fn clip(file: &Path, colors: u8) {
        let file = std::fs::File::create(file).unwrap();
        let mut encoder = Encoder::new(file, 64, 32, &[]).unwrap();
        for color in 0..colors {
            let pixels = [color * 30, 0, 0].repeat(64 * 32);
            let mut frame = Frame::from_rgb(64, 32, &pixels);
            frame.delay = 50;
            encoder.write_frame(&frame).unwrap();
        }
    }

    #[test]
    fn every_screen_of_a_clip_is_drawn() {
        let root = tempfile::tempdir().unwrap();
        let file = root.path().join("clip.gif");
        clip(&file, 8);
        let (found, seconds) = from_gif(&file).unwrap();
        let sheets = draw(&file, root.path(), "clip").unwrap();

        assert_eq!(found.len(), 8);
        assert!((seconds - 4.0).abs() < 1e-9);
        let names: Vec<_> = sheets
            .iter()
            .map(|file| file.file_name().unwrap())
            .collect();
        assert_eq!(names, ["clip frames 1.png", "clip frames 2.png"]);
        assert!(std::fs::read(&sheets[1]).unwrap().starts_with(b"\x89PNG"));
    }

    #[test]
    fn a_file_that_is_not_a_clip_is_refused() {
        let root = tempfile::tempdir().unwrap();
        for name in ["clip.gif", "clip.mp4"] {
            let file = root.path().join(name);
            std::fs::write(&file, "動画ではない").unwrap();
            assert!(draw(&file, root.path(), "clip").is_err(), "{name}");
        }
    }

    #[test]
    fn times_are_written_to_a_tenth_of_a_second() {
        assert_eq!(clock(3.26), "0:03.3");
        assert_eq!(clock(59.97), "0:59.9");
        assert_eq!(clock(61.0), "1:01.0");
    }
}
