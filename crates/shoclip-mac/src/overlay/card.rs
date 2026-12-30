//! 撮った後の知らせ。カニが、撮ったものの写真を差し出す。

use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{NSCellImagePosition, NSFont, NSImage, NSImageScaling, NSImageView, NSView};
use objc2_core_foundation::{CGPoint, CGSize};
use objc2_core_graphics::CGImage;
use shoclip_core::geometry::Rect;

use super::crab::{CRAB, Crab};
use super::grip::{Grip, Moves};
use super::handle::{Handle, LIFT, Offer};
use super::hud::{Made, Message, Mood, Press};
use super::parts::{Boxed, Button, Color, EDGE, RADIUS, edge, fill, label, name, rect, text};
use crate::glyph::{AGENT, CHECK, FOLDER, glyph};

const PHOTO: f64 = 216.0;
const TAG: f64 = 24.0;
/// 写真の白いふち。暗い画面の上でも、写真の端が分かる。
const PAPER: f64 = 3.0;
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
        if what == Press::CopyForAgent {
            button.setImage(Some(&glyph(AGENT, 16.0, 5.0, Color::DARK.ns())));
            button.setImagePosition(NSCellImagePosition::ImageLeading);
            button.setImageHugsTitle(true);
        }
        let width = button.width();
        button.setFrameSize(CGSize::new(width, BUTTON));
        button
    };
    let aside = message.button.map(|(title, what)| button(title, what));
    let room = (!message.room.is_empty()).then(|| button(message.room, Press::CopyForAgent));
    let wide = [&aside, &room].into_iter().flatten();
    let wide = wide.map(|button| button.frame().size.width);
    let wide = wide.fold(PHOTO, |wide, width| wide.max(PHOTO / 2.0 + ASIDE + width));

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
    let view = Grip::new(
        Rect::new(0.0, 0.0, size.width, size.height),
        Moves::Window,
        mtm,
    );
    let crab = Crab::new(middle - CRAB / 2.0, top, message.mood == Mood::Sad, mtm);

    let mut progress = None;
    if has_photo {
        let (photo, image) = photo(message, mtm);
        if let Some(tag) = tag {
            tag.setFrameOrigin(CGPoint::new(GAP, GAP));
            photo.addSubview(&tag);
        }
        progress = message.progress.map(|value| track(value, &photo, mtm));
        let place = Rect::new(0.0, 0.0, PHOTO, LIFT + height(message.thumbnail));
        let offer = Offer {
            files: message.files.to_vec(),
            image,
            photo,
            crab: crab.clone(),
            tell: press.clone(),
        };
        view.addSubview(&Handle::new(place, offer, message.tip, mtm));
    } else if let Some(tag) = tag {
        tag.setFrameOrigin(CGPoint::new(middle - long / 2.0, 0.0));
        view.addSubview(&tag);
    }
    view.addSubview(&crab);

    let below = size.height - GAP - BUTTON;
    if let Some(title) = message.reveal {
        let reveal = new_button("", Press::Reveal, press, mtm);
        reveal.setImage(Some(&glyph(FOLDER, 16.0, 0.0, Color::DARK.ns())));
        reveal.setImagePosition(NSCellImagePosition::ImageOnly);
        reveal.setToolTip(Some(&text(title)));
        name(&reveal, title);
        reveal.setFrame(rect(Rect::new(0.0, below, BUTTON, BUTTON)));
        view.addSubview(&reveal);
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
    }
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
    let around = (EDGE + PAPER) * 2.0;
    ((PHOTO - around) * ratio + around)
        .round()
        .clamp(88.0, 162.0)
}

fn photo(
    message: &Message<'_>,
    mtm: MainThreadMarker,
) -> (Retained<Boxed>, Option<Retained<NSImage>>) {
    let tall = height(message.thumbnail);
    let photo = Boxed::new(Rect::new(0.0, LIFT, PHOTO, tall), mtm);
    let paper = Boxed::new(Rect::new(0.0, 0.0, PHOTO, tall), mtm);
    fill(&paper, &Color::WHITE.ns(), GAP);
    edge(&paper, Color::DARK, EDGE);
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
        back.addSubview(&picture);
    }
    if let Some(length) = message.length {
        let font = NSFont::monospacedDigitSystemFontOfSize_weight(12.0, 0.0);
        let length = label(length, &font, Color::WHITE, mtm);
        let CGSize { width, height } = length.frame().size;
        let place = Rect::new(
            PHOTO - GAP - width - 8.0,
            tall - GAP - 18.0,
            width + 8.0,
            18.0,
        );
        let badge = Boxed::new(place, mtm);
        fill(&badge, &Color::BLACK.fade(0.78), 4.0);
        length.setFrameOrigin(CGPoint::new(4.0, (18.0 - height) / 2.0));
        badge.addSubview(&length);
        photo.addSubview(&badge);
    }
    (photo, image)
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
