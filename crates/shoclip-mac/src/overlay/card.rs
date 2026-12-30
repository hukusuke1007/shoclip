//! 撮った後の知らせ。カニが、撮ったものの写真を差し出す。

use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{NSCellImagePosition, NSFont, NSImage, NSImageScaling, NSImageView, NSView};
use objc2_core_foundation::{CGPoint, CGSize};
use objc2_core_graphics::CGImage;
use shoclip_core::geometry::{Rect, Size};

use super::crab::{CRAB, Crab};
use super::glass::{Tone, chip, pane};
use super::grip::{Grip, Moves};
use super::handle::{Handle, LIFT, Offer};
use super::hud::{Made, Message, Mood, Press, Shape};
use super::parts::{Boxed, Button, Color, bends, fill, label, name, rect, text};
use super::player::{BAR, player as new_player};
use crate::glyph::{CHECK, CROSS, FOLDER, KEEP, Line, TRASH, glyph};

const PHOTO: f64 = 216.0;
const TAG: f64 = 24.0;
/// 札の中の、左右の余白。
const SIDE: f64 = 10.0;
/// 写真の上に置く、閉じるボタンの大きさ。
const CLOSE: f64 = 28.0;
/// 閉じるボタンと、写真や札との間。
const NEAR: f64 = 4.0;
/// 写真のまわりに見せるガラスの幅。
const RIM: f64 = 6.0;
const AROUND: f64 = RIM * 2.0;
/// ガラスの角の丸み。中の写真は、同じ中心で `RIM` だけ小さくする。
const ROUND: f64 = 17.0;
/// 写真を小さくするときの、幅の下限。カニと、左右のボタンが重ならない。
const LEAST: f64 = 160.0;
/// 写真がないときの、札の幅の上限。
const WIDEST: f64 = 340.0;
const BUTTON: f64 = 34.0;
/// 写真とボタンの間。
const APART: f64 = 11.0;
/// 札や進み具合の、写真のガラスの端からの間。
const INSET: f64 = RIM + 5.0;
/// カニが、写真の下の端に重なる高さ。
const HOLD: f64 = 40.0;
/// カニの真ん中から、右のボタンまで。
const ASIDE: f64 = 54.0;
/// 写真がないときの、札の下の端からカニの絵の上の端まで。ハサミの上の余白だけ詰める。
const UNDER: f64 = -2.0;

pub(super) fn card(
    message: &Message<'_>,
    press: &Rc<dyn Fn(Press)>,
    mtm: MainThreadMarker,
) -> Made {
    let has_photo = message.thumbnail.is_some() || !message.files.is_empty();
    let tone = Tone::of(message.thumbnail, mtm);
    let aside = message.button.map(|(title, what)| {
        let button = new_button(title, what, (tone, press), mtm);
        let width = button.width();
        (button, width)
    });
    let wide = aside
        .as_ref()
        .map_or(PHOTO, |(_, width)| PHOTO.max(PHOTO / 2.0 + ASIDE + width));

    // 処理中はボタンを出さないが、終わったときに写真が動かないように、場所は空けておく。
    let above = if has_photo { CLOSE + NEAR } else { 0.0 };
    let beside = message.close.map_or(0.0, |_| NEAR + TAG);
    let widest = if has_photo {
        PHOTO - INSET * 2.0
    } else {
        WIDEST
    };
    let tag = message
        .title
        .map(|title| tag(title, message.mood, (widest, has_photo), tone, mtm));
    let long = tag.as_ref().map_or(0.0, |tag| tag.frame().size.width);
    let (middle, top) = if has_photo {
        let top = above + LIFT + height(message.thumbnail) - HOLD;
        (PHOTO / 2.0, top)
    } else {
        ((long + beside).max(CRAB) / 2.0, TAG + UNDER)
    };
    let size = CGSize::new(if has_photo { wide } else { middle * 2.0 }, top + CRAB);
    let has_bar = message.film.is_some_and(|film| film.seconds.is_some());
    let under = if has_bar { BAR + 2.0 } else { 0.0 };
    let view = Grip::new(
        Rect::new(0.0, 0.0, size.width, size.height + under),
        Moves::Window,
        mtm,
    );
    let crab = Crab::new(middle - CRAB / 2.0, top, message.mood == Mood::Sad, mtm);
    bends::bottom_middle(&crab);

    let (mut progress, mut player) = (None, None);
    if has_photo {
        let (photo, stage, image) = photo(message, tone, mtm);
        if let Some(tag) = tag {
            tag.setFrameOrigin(CGPoint::new(INSET, INSET));
            photo.addSubview(&tag);
        }
        progress = message
            .progress
            .map(|value| track(value, &photo, tone, mtm));
        if let (Some(film), Some(file)) = (message.film, message.files.first()) {
            let place = Rect::new(0.0, size.height + 2.0, PHOTO, BAR);
            let on = (&**photo, stage);
            player = Some(new_player(
                film,
                file.clone(),
                on,
                (&view, place),
                (tone, press),
                mtm,
            ));
        }
        let place = Rect::new(0.0, above, PHOTO, LIFT + height(message.thumbnail));
        let offer = Offer {
            files: message.files.to_vec(),
            image,
            photo,
            crab: crab.clone(),
            tell: press.clone(),
            can_play: message.film.is_some(),
        };
        let handle = Handle::new(place, offer, message.tip, mtm);
        bends::fill(&handle);
        view.addSubview(&handle);
        let place = Rect::new(PHOTO - CLOSE, 0.0, CLOSE, CLOSE);
        if let Some(close) = close(message, place, (tone, press), mtm) {
            bends::right(&close);
            view.addSubview(&close);
        }
    } else if let Some(tag) = tag {
        let left = middle - (long + beside) / 2.0;
        tag.setFrameOrigin(CGPoint::new(left, 0.0));
        view.addSubview(&tag);
        let place = Rect::new(left + long + NEAR, 0.0, TAG, TAG);
        if let Some(close) = close(message, place, (tone, press), mtm) {
            view.addSubview(&close);
        }
    }
    view.addSubview(&crab);

    let below = size.height - (CRAB - HOLD) + APART;
    marks(message, &view, below, (tone, press), mtm);
    if let Some((button, width)) = aside {
        let place = Rect::new(middle + ASIDE, below, width, BUTTON);
        view.addSubview(&on_pane(&button, place, tone, mtm));
    }
    Made {
        view,
        time: None,
        progress,
        crab: (message.mood == Mood::Busy).then_some(crab),
        player,
        shape: shape(message, size.height + under, long),
    }
}

/// 閉じるボタン。保存できているものなら、残して閉じることが分かるように、保存の印にする。
fn close(
    message: &Message<'_>,
    place: Rect,
    (tone, press): (Tone, &Rc<dyn Fn(Press)>),
    mtm: MainThreadMarker,
) -> Option<Retained<Boxed>> {
    let title = message.close?;
    let mark = if message.is_saved { KEEP } else { CROSS };
    let button = new_button("", Press::Close, (tone, press), mtm);
    button.setImage(Some(&glyph(mark, 15.0, 0.0, tone.ink().ns())));
    button.setImagePosition(NSCellImagePosition::ImageOnly);
    button.setToolTip(Some(&text(title)));
    name(&button, title);
    Some(on_pane(&button, place, tone, mtm))
}

/// カニの両脇の、印だけのボタン。`below` は、上の端の高さ。
fn marks(
    message: &Message<'_>,
    view: &NSView,
    below: f64,
    (tone, press): (Tone, &Rc<dyn Fn(Press)>),
    mtm: MainThreadMarker,
) {
    let marked = |title: &str, what: Press, mark: &'static [Line], x: f64| {
        let button = new_button("", what, (tone, press), mtm);
        button.setImage(Some(&glyph(mark, 16.0, 0.0, tone.ink().ns())));
        button.setImagePosition(NSCellImagePosition::ImageOnly);
        button.setToolTip(Some(&text(title)));
        name(&button, title);
        let pane = on_pane(&button, Rect::new(x, below, BUTTON, BUTTON), tone, mtm);
        view.addSubview(&pane);
        pane
    };
    if let Some(title) = message.reveal {
        bends::bottom_left(&marked(title, Press::Reveal, FOLDER, 0.0));
    }
    if let Some(title) = message.trash {
        bends::bottom_right(&marked(title, Press::Trash, TRASH, PHOTO - BUTTON));
    }
}

fn on_pane(button: &Button, place: Rect, tone: Tone, mtm: MainThreadMarker) -> Retained<Boxed> {
    let pane = pane(place, place.height / 2.0, tone, mtm);
    button.setFrame(rect(Rect::new(0.0, 0.0, place.width, place.height)));
    pane.addSubview(button);
    pane
}

/// `whole` は知らせの高さ、`tag` は札の幅。大きさを変えられるのは、動画だけ。
fn shape(message: &Message<'_>, whole: f64, tag: f64) -> Option<Shape> {
    let tall = height(message.thumbnail);
    message.film.map(|_| Shape {
        photo: Size {
            width: PHOTO,
            height: tall,
        },
        around: AROUND,
        rest: whole - tall,
        least: LEAST.max(tag + INSET * 2.0),
    })
}

fn new_button(
    title: &str,
    what: Press,
    (tone, press): (Tone, &Rc<dyn Fn(Press)>),
    mtm: MainThreadMarker,
) -> Retained<Button> {
    let press = press.clone();
    Button::new(title, tone.button(BUTTON / 2.0), move || press(what), mtm)
}

/// 写真の高さ。細長い範囲でも、札とカニが重ならない高さを取る。
fn height(image: Option<&CGImage>) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let ratio = image.map_or(0.625, |image| {
        CGImage::height(Some(image)) as f64 / CGImage::width(Some(image)).max(1) as f64
    });
    ((PHOTO - AROUND) * ratio + AROUND)
        .round()
        .clamp(88.0, 162.0)
}

fn photo(
    message: &Message<'_>,
    tone: Tone,
    mtm: MainThreadMarker,
) -> (Retained<Boxed>, Retained<Boxed>, Option<Retained<NSImage>>) {
    let tall = height(message.thumbnail);
    let photo = pane(Rect::new(0.0, LIFT, PHOTO, tall), ROUND, tone, mtm);
    bends::fill(&photo);
    let (width, tall_inside) = (PHOTO - AROUND, tall - AROUND);
    // 高さの端数で、絵の横に細いすき間が空かないように、少しはみ出させる。
    let all = rect(Rect::new(-1.0, -1.0, width + 2.0, tall_inside + 2.0));
    let back = Boxed::new(Rect::new(RIM, RIM, width, tall_inside), mtm);
    let is_busy = message.mood == Mood::Busy;
    fill(&back, &tone.paper().ns(), ROUND - RIM);
    if let Some(layer) = back.layer() {
        layer.setMasksToBounds(true);
    }
    bends::fill(&back);
    photo.addSubview(&back);
    let size = CGSize::new(0.0, 0.0);
    let image = message.thumbnail;
    let image = image.map(|image| NSImage::initWithCGImage_size(NSImage::alloc(), image, size));
    if let Some(image) = &image {
        let picture = NSImageView::imageViewWithImage(image, mtm);
        picture.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
        picture.setFrame(all);
        // 札と進み具合が、絵に紛れないようにする。
        picture.setAlphaValue(if is_busy { 0.55 } else { 1.0 });
        bends::fill(&picture);
        back.addSubview(&picture);
    }
    // 再生するときに、動画を絵の上に重ねる。
    let stage = Boxed::new(Rect::new(-1.0, -1.0, width + 2.0, tall_inside + 2.0), mtm);
    bends::fill(&stage);
    back.addSubview(&stage);
    (photo, stage, image)
}

/// 撮れなかったことなどを伝える札。写真があれば、その左上に載せる。
fn tag(
    title: &str,
    mood: Mood,
    (widest, has_photo): (f64, bool),
    tone: Tone,
    mtm: MainThreadMarker,
) -> Retained<Boxed> {
    let (is_done, is_sad) = (mood == Mood::Done, mood == Mood::Sad);
    let font = NSFont::systemFontOfSize_weight(13.0, 0.3);
    let ink = if is_sad { Color::WHITE } else { tone.ink() };
    let title = label(title, &font, ink, mtm);
    let CGSize { width, height } = title.frame().size;
    let left = if is_done { 26.0 } else { SIDE };
    let width = width.ceil().min(widest - left - SIDE);
    let place = Rect::new(0.0, 0.0, left + width + SIDE, TAG);
    let base = if has_photo || is_sad { chip } else { pane };
    let tag = base(place, TAG / 2.0, tone, mtm);
    if is_sad {
        fill(&tag, &Color::BAD.ns(), TAG / 2.0);
    }
    title.setFrame(rect(Rect::new(left, (TAG - height) / 2.0, width, height)));
    tag.addSubview(&title);
    if is_done {
        let check = NSImageView::imageViewWithImage(&glyph(CHECK, 14.0, 0.0, ink.ns()), mtm);
        check.setFrame(rect(Rect::new(9.0, 5.0, 14.0, 14.0)));
        tag.addSubview(&check);
    }
    tag
}

fn track(value: f64, photo: &NSView, tone: Tone, mtm: MainThreadMarker) -> (Retained<Boxed>, f64) {
    let full = PHOTO - INSET * 2.0;
    let track = Boxed::new(Rect::new(INSET, INSET + TAG + 8.0, full, 4.0), mtm);
    fill(&track, &tone.track(), 2.0);
    let done = Boxed::new(Rect::new(0.0, 0.0, full * value, 4.0), mtm);
    fill(&done, &tone.ink().ns(), 2.0);
    track.addSubview(&done);
    photo.addSubview(&track);
    (done, full)
}
