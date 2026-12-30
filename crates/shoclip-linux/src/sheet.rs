//! AI エージェントに渡す、代表のコマを並べた画像。多くのエージェントは、動画の中身を見られない。

use std::path::{Path, PathBuf};

use gtk::cairo::{Context, Format, ImageSurface};
use gtk::pango::FontDescription;
use shoclip_core::moments::{Step, moments};
use shoclip_core::sheet::{GAP, LINE, MOST_SHEETS, PER_SHEET, layout};
use shoclip_core::trouble::Trouble;

use crate::film::Film;
use crate::pixels::{Image, View};
use crate::still::save;

/// 変化を見るときの幅。小さな文字の変化も残り、比べるのが速い。
const SMALL: f64 = 320.0;
/// 各色の差がこれを超えたら、変わったとみなす。
const TOLERANCE: u8 = 12;

/// `clip` のコマを並べた画像を、`folder` に作る。`name` はファイル名に使う。
///
/// # Errors
/// 動画を読めないとき、または `folder` に書けないとき。
pub fn draw(clip: &Path, folder: &Path, name: &str) -> Result<Vec<PathBuf>, String> {
    let why = |trouble: Trouble| format!("{trouble:?}");
    let (pictures, seconds) = read(clip).map_err(why)?;
    // エージェントが読むので、表示言語に関わらず英語にする。
    let title = format!("{seconds:.1} s in total. Left to right, top to bottom");
    let sheets = pictures.len().div_ceil(PER_SHEET);
    pictures
        .chunks(PER_SHEET)
        .enumerate()
        .map(|(at, pictures)| {
            let part = if sheets > 1 {
                format!("  {}/{sheets}", at + 1)
            } else {
                String::new()
            };
            let title = format!("{title}{part}");
            let file = folder.join(format!("{name} frames {}.png", at + 1));
            let image = sheet(pictures, at * PER_SHEET + 1, &title);
            let image = image.map_err(|error| error.to_string())?;
            if save(&image, &file) {
                Ok(file)
            } else {
                Err("コマの画像を書けませんでした".into())
            }
        })
        .collect()
}

struct Moment {
    image: Image,
    seconds: f64,
}

fn read(clip: &Path) -> Result<(Vec<Moment>, f64), Trouble> {
    let film = Film::open(clip)?;
    let mut steps = Steps::default();
    while let Some(picture) = film.next()? {
        picture.show(|view| steps.add(view, picture.seconds()))?;
    }
    let picked = moments(&steps.found, PER_SHEET * MOST_SHEETS);
    let mut images = Vec::new();
    for at in picked {
        let seconds = steps.found[at].seconds;
        if let Some(image) = film.at(seconds)? {
            images.push(Moment { image, seconds });
        }
    }
    Ok((images, film.seconds))
}

/// 1枚ずつ前と比べ、画素は覚えておかない。
#[derive(Default)]
struct Steps {
    found: Vec<Step>,
    before: Vec<u8>,
}

impl Steps {
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss
    )]
    fn add(&mut self, picture: View<'_>, seconds: f64) {
        let ratio = (SMALL / picture.width.max(1) as f64).min(1.0);
        let side = |length: usize| ((length as f64 * ratio).round() as usize).max(1);
        let (width, height) = (side(picture.width), side(picture.height));
        let small = picture.scaled(width, height).pixels;
        let (new, old) = (small.as_chunks::<4>().0, self.before.as_chunks::<4>().0);
        let differs = |(new, old): &(&[u8; 4], &[u8; 4])| {
            new != old && (0..3).any(|at| new[at].abs_diff(old[at]) > TOLERANCE)
        };
        let changed = new.iter().zip(old).filter(differs).count();
        let change = changed as f64 / new.len().max(1) as f64;
        self.found.push(Step { seconds, change });
        self.before = small;
    }
}

/// cairo で使える形にする。
pub(crate) fn surface(image: &Image) -> Result<ImageSurface, gtk::cairo::Error> {
    let side = |length: usize| i32::try_from(length).map_err(|_| gtk::cairo::Error::InvalidSize);
    let (width, height) = image.size();
    ImageSurface::create_for_data(
        image.pixels.clone(),
        Format::Rgb24,
        side(width)?,
        side(height)?,
        side(width * 4)?,
    )
}

/// `from` は、最初のコマの番号。2枚目の画像では、1枚目の続きから数える。
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss
)]
fn sheet(moments: &[Moment], from: usize, title: &str) -> Result<Image, gtk::cairo::Error> {
    let (wide, tall) = moments.first().map_or((1, 1), |first| first.image.size());
    let layout = layout(moments.len(), wide as f64, tall as f64);
    let (width, height) = layout.size();
    let mut canvas = ImageSurface::create(Format::Rgb24, width as i32, height as i32)?;
    let context = Context::new(&canvas)?;
    context.set_source_rgb(0.11, 0.11, 0.12);
    context.paint()?;
    write(&context, title, GAP, GAP)?;
    for (at, moment) in moments.iter().enumerate() {
        let (x, y) = layout.place(at);
        write(
            &context,
            &format!("{}  {}", from + at, clock(moment.seconds)),
            x,
            y,
        )?;
        let (wide, tall) = (layout.width.max(1.0), layout.height.max(1.0));
        let small = moment.image.view().scaled(wide as usize, tall as usize);
        context.set_source_surface(&surface(&small)?, x, y + LINE)?;
        context.paint()?;
    }
    drop(context);
    let (width, height) = (canvas.width() as usize, canvas.height() as usize);
    let stride = canvas.stride() as usize;
    let data = canvas.data().map_err(|_| gtk::cairo::Error::ReadError)?;
    let rows = data.chunks_exact(stride).take(height);
    let pixels = rows.flat_map(|row| &row[..width * 4]).copied().collect();
    Ok(Image {
        pixels,
        width,
        height,
    })
}

fn write(context: &Context, text: &str, x: f64, y: f64) -> Result<(), gtk::cairo::Error> {
    let layout = pangocairo::functions::create_layout(context);
    let mut font = FontDescription::from_string("sans-serif");
    font.set_absolute_size(15.0 * f64::from(gtk::pango::SCALE));
    layout.set_font_description(Some(&font));
    layout.set_text(text);
    context.set_source_rgb(1.0, 1.0, 1.0);
    context.move_to(x, y + 1.0);
    pangocairo::functions::show_layout(context, &layout);
    context.status()
}

fn clock(seconds: f64) -> String {
    let minutes = (seconds / 60.0).floor();
    format!("{minutes}:{:04.1}", (seconds - minutes * 60.0).min(59.9))
}
