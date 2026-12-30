//! 撮った後の知らせ。カニが、撮ったものの写真を差し出す。

use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{NSCellImagePosition, NSFont, NSImage, NSImageScaling, NSImageView, NSView};
use objc2_core_foundation::{CGPoint, CGSize};
use objc2_core_graphics::CGImage;
use shoclip_core::geometry::{Rect, Size};

use super::crab::{CRAB, Crab};
use super::grip::{Grip, Moves};
use super::handle::{Handle, LIFT, Offer};
use super::hud::{Made, Message, Mood, Press, Shape};
use super::parts::{
    Boxed, Button, Color, EDGE, RADIUS, bends, edge, fill, label, name, rect, text,
};
use super::player::{BAR, player as new_player};
use crate::glyph::{CHECK, FOLDER, Line, TRASH, glyph};

const PHOTO: f64 = 216.0;
const TAG: f64 = 24.0;
/// 写真の白いふち。暗い画面の上でも、写真の端が分かる。
const PAPER: f64 = 2.0;
/// 縁と白いふちの、両側を合わせた幅。
const AROUND: f64 = (EDGE + PAPER) * 2.0;
/// 写真を小さくするときの、幅の下限。カニと、左右のボタンが重ならない。
const LEAST: f64 = 160.0;
/// 写真がないときの、札の幅の上限。
const WIDEST: f64 = 340.0;
const BUTTON: f64 = 32.0;
const GAP: f64 = 8.0;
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
    let button = |title: &str, what: Press| {
        let button = new_button(title, what, press, mtm);
        let width = button.width();
        button.setFrameSize(CGSize::new(width, BUTTON));
        button
    };
    let aside = message.button.map(|(title, what)| button(title, what));
    let wide = aside.as_ref().map_or(PHOTO, |button| {
        PHOTO.max(PHOTO / 2.0 + ASIDE + button.frame().size.width)
    });

    let widest = if has_photo { wide - GAP * 2.0 } else { WIDEST };
    let tag = message
        .title
        .map(|title| tag(title, message.mood, widest, mtm));
    let long = tag.as_ref().map_or(0.0, |tag| tag.frame().size.width);
    let (middle, top) = if has_photo {
        (PHOTO / 2.0, LIFT + height(message.thumbnail) - HOLD)
    } else {
        (long.max(CRAB) / 2.0, TAG + UNDER)
    };
    let size = CGSize::new(if has_photo { wide } else { middle * 2.0 }, top + CRAB);
    let has_bar = message.film.is_some_and(|film| film.seconds.is_some());
    let under = if has_bar { BAR } else { 0.0 };
    let view = Grip::new(
        Rect::new(0.0, 0.0, size.width, size.height + under),
        Moves::Window,
        mtm,
    );
    let crab = Crab::new(middle - CRAB / 2.0, top, message.mood == Mood::Sad, mtm);
    bends::bottom_middle(&crab);

    let (mut progress, mut player) = (None, None);
    if has_photo {
        let (photo, stage, image) = photo(message, mtm);
        if let Some(tag) = tag {
            tag.setFrameOrigin(CGPoint::new(GAP, GAP));
            photo.addSubview(&tag);
        }
        progress = message.progress.map(|value| track(value, &photo, mtm));
        if let (Some(film), Some(file)) = (message.film, message.files.first()) {
            let place = Rect::new(0.0, size.height, PHOTO, BAR);
            let on = (&**photo, stage);
            player = Some(new_player(
                film,
                file.clone(),
                on,
                (&view, place),
                press,
                mtm,
            ));
        }
        let place = Rect::new(0.0, 0.0, PHOTO, LIFT + height(message.thumbnail));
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
    } else if let Some(tag) = tag {
        tag.setFrameOrigin(CGPoint::new(middle - long / 2.0, 0.0));
        view.addSubview(&tag);
    }
    view.addSubview(&crab);

    let below = size.height - GAP - BUTTON;
    let marked = |title: &str, what: Press, mark: &'static [Line], x: f64| {
        let button = new_button("", what, press, mtm);
        button.setImage(Some(&glyph(mark, 16.0, 0.0, Color::DARK.ns())));
        button.setImagePosition(NSCellImagePosition::ImageOnly);
        button.setToolTip(Some(&text(title)));
        name(&button, title);
        button.setFrame(rect(Rect::new(x, below, BUTTON, BUTTON)));
        view.addSubview(&button);
        button
    };
    if let Some(title) = message.reveal {
        bends::bottom_left(&marked(title, Press::Reveal, FOLDER, 0.0));
    }
    if let Some(title) = message.trash {
        bends::bottom_right(&marked(title, Press::Trash, TRASH, PHOTO - BUTTON));
    }
    if let Some(aside) = aside {
        aside.setFrameOrigin(CGPoint::new(middle + ASIDE, below));
        view.addSubview(&aside);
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
        least: LEAST.max(tag + GAP * 2.0),
    })
}

fn new_button(
    title: &str,
    what: Press,
    press: &Rc<dyn Fn(Press)>,
    mtm: MainThreadMarker,
) -> Retained<Button> {
    let press = press.clone();
    let colors = (Color::WHITE, Color::WHITE_HOVER, Color::DARK);
    let button = Button::new(title, colors, move || press(what), mtm);
    edge(&button, Color::DARK, EDGE);
    button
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
    mtm: MainThreadMarker,
) -> (Retained<Boxed>, Retained<Boxed>, Option<Retained<NSImage>>) {
    let tall = height(message.thumbnail);
    let photo = Boxed::new(Rect::new(0.0, LIFT, PHOTO, tall), mtm);
    let paper = Boxed::new(Rect::new(0.0, 0.0, PHOTO, tall), mtm);
    fill(&paper, &Color::WHITE.ns(), GAP);
    edge(&paper, Color::DARK, EDGE);
    bends::fill(&photo);
    bends::fill(&paper);
    photo.addSubview(&paper);
    let around = EDGE + PAPER;
    let (width, tall_inside) = (PHOTO - around * 2.0, tall - around * 2.0);
    // 高さの端数で、絵の横に細いすき間が空かないように、少しはみ出させる。
    let all = rect(Rect::new(-1.0, -1.0, width + 2.0, tall_inside + 2.0));
    let back = Boxed::new(Rect::new(around, around, width, tall_inside), mtm);
    let is_busy = message.mood == Mood::Busy;
    let color = if is_busy { Color::WHITE } else { Color::DARK };
    fill(&back, &color.ns(), GAP - around);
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

/// 写真の左上に載せる札。
fn tag(title: &str, mood: Mood, widest: f64, mtm: MainThreadMarker) -> Retained<Boxed> {
    let (is_done, is_sad) = (mood == Mood::Done, mood == Mood::Sad);
    let font = NSFont::systemFontOfSize_weight(13.0, 0.3);
    let (back, ink) = if is_sad {
        (Color::BAD, Color::WHITE)
    } else {
        (Color::WHITE, Color::DARK)
    };
    let title = label(title, &font, ink, mtm);
    let CGSize { width, height } = title.frame().size;
    let left = if is_done { 26.0 } else { GAP };
    let width = width.ceil().min(widest - left - GAP);
    let tag = Boxed::new(Rect::new(0.0, 0.0, left + width + GAP, TAG), mtm);
    fill(&tag, &back.ns(), RADIUS);
    // 面の色と逆の縁を付けて、どの背景でも端が分かるようにする。
    edge(&tag, ink, EDGE);
    title.setFrame(rect(Rect::new(left, (TAG - height) / 2.0, width, height)));
    tag.addSubview(&title);
    if is_done {
        let check =
            NSImageView::imageViewWithImage(&glyph(CHECK, 14.0, 0.0, Color::DARK.ns()), mtm);
        check.setFrame(rect(Rect::new(8.0, 5.0, 14.0, 14.0)));
        tag.addSubview(&check);
    }
    tag
}

fn track(value: f64, photo: &NSView, mtm: MainThreadMarker) -> (Retained<Boxed>, f64) {
    let full = PHOTO - GAP * 2.0;
    let track = Boxed::new(Rect::new(GAP, GAP * 2.0 + TAG, full, 4.0), mtm);
    fill(&track, &Color::TRACK.ns(), 2.0);
    let done = Boxed::new(Rect::new(0.0, 0.0, full * value, 4.0), mtm);
    fill(&done, &Color::DARK.ns(), 2.0);
    track.addSubview(&done);
    photo.addSubview(&track);
    (done, full)
}
