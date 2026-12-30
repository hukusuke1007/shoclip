//! 撮った後の知らせ。カニが、撮ったものの写真を差し出す。

use std::rc::Rc;

use objc2::rc::Retained;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSBezierPath, NSCellImagePosition, NSFont, NSImage, NSImageScaling, NSImageView,
    NSLineCapStyle, NSLineJoinStyle, NSView,
};
use objc2_core_foundation::{CGPoint, CGSize};
use objc2_core_graphics::CGImage;
use objc2_foundation::NSRect;
use shoclip_core::geometry::Rect;

use super::crab::{CRAB, Crab};
use super::grip::{Grip, Moves};
use super::handle::{Handle, LIFT, Offer};
use super::hud::{Made, Message, Mood, Press};
use super::parts::{Boxed, Button, Color, RADIUS, fill, label, name, rect, text};

const PHOTO: f64 = 216.0;
const TAG: f64 = 24.0;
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

type Line = &'static [(f64, f64)];
const CHECK: &[Line] = &[&[(3.0, 8.5), (6.5, 12.0), (13.0, 4.5)]];
const FOLDER: &[Line] = &[&[
    (1.8, 12.3),
    (1.8, 3.6),
    (2.4, 3.0),
    (6.0, 3.0),
    (7.5, 4.8),
    (13.6, 4.8),
    (14.2, 5.4),
    (14.2, 12.6),
    (13.6, 13.2),
    (2.4, 13.2),
    (1.8, 12.3),
]];
const PROMPT: &[Line] = &[
    &[(2.0, 4.0), (6.0, 8.0), (2.0, 12.0)],
    &[(8.5, 12.5), (14.0, 12.5)],
];

pub(super) fn card(
    message: &Message<'_>,
    press: &Rc<dyn Fn(Press)>,
    mtm: MainThreadMarker,
) -> Made {
    let has_photo = message.thumbnail.is_some() || !message.files.is_empty();
    let button = |title: &str, what: Press| {
        let button = new_button(title, what, press, mtm);
        if what == Press::CopyForAgent {
            button.setImage(Some(&icon(PROMPT, 16.0)));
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
    let tag = tag(message, widest, mtm);
    let (middle, top) = if has_photo {
        (PHOTO / 2.0, LIFT + height(message.thumbnail) - HOLD)
    } else {
        (tag.frame().size.width.max(CRAB) / 2.0, TAG + UNDER)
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
        tag.setFrameOrigin(CGPoint::new(GAP, GAP));
        photo.addSubview(&tag);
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
    } else {
        tag.setFrameOrigin(CGPoint::new(middle - tag.frame().size.width / 2.0, 0.0));
        view.addSubview(&tag);
    }
    view.addSubview(&crab);

    let below = size.height - GAP - BUTTON;
    if let Some(title) = message.reveal {
        let reveal = new_button("", Press::Reveal, press, mtm);
        reveal.setImage(Some(&icon(FOLDER, 16.0)));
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
    let colors = (Color::DARK, Color::CONTROL);
    Button::new(title, colors, move || press(what), mtm)
}

/// 写真の高さ。細長い範囲でも、札とカニが重ならない高さを取る。
fn height(image: Option<&CGImage>) -> f64 {
    #[allow(clippy::cast_precision_loss)]
    let ratio = image.map_or(0.625, |image| {
        CGImage::height(Some(image)) as f64 / CGImage::width(Some(image)).max(1) as f64
    });
    (PHOTO * ratio).round().clamp(88.0, 162.0)
}

fn photo(
    message: &Message<'_>,
    mtm: MainThreadMarker,
) -> (Retained<Boxed>, Option<Retained<NSImage>>) {
    let tall = height(message.thumbnail);
    let photo = Boxed::new(Rect::new(0.0, LIFT, PHOTO, tall), mtm);
    let all = rect(Rect::new(0.0, 0.0, PHOTO, tall));
    let back = Boxed::new(Rect::new(0.0, 0.0, PHOTO, tall), mtm);
    let is_busy = message.mood == Mood::Busy;
    let color = if is_busy { Color::WHITE } else { Color::DARK };
    fill(&back, &color.ns(), GAP);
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
fn tag(message: &Message<'_>, widest: f64, mtm: MainThreadMarker) -> Retained<Boxed> {
    let (is_done, is_sad) = (message.mood == Mood::Done, message.mood == Mood::Sad);
    let font = NSFont::systemFontOfSize_weight(13.0, 0.3);
    let color = if is_sad { Color::WHITE } else { Color::INK };
    let title = label(message.title, &font, color, mtm);
    let CGSize { width, height } = title.frame().size;
    let left = if is_done { 26.0 } else { GAP };
    let width = width.ceil().min(widest - left - GAP);
    let tag = Boxed::new(Rect::new(0.0, 0.0, left + width + GAP, TAG), mtm);
    let back = if is_sad { Color::BAD } else { Color::DARK };
    fill(&tag, &back.ns(), RADIUS);
    title.setFrame(rect(Rect::new(left, (TAG - height) / 2.0, width, height)));
    tag.addSubview(&title);
    if is_done {
        let check = NSImageView::imageViewWithImage(&icon(CHECK, 14.0), mtm);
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

/// 16 の升目に引いた線の印。
fn icon(lines: &'static [Line], side: f64) -> Retained<NSImage> {
    let draw = block2::RcBlock::new(move |_: NSRect| {
        Color::INK.ns().setStroke();
        let scale = side / 16.0;
        let at = |(x, y): (f64, f64)| CGPoint::new(x * scale, y * scale);
        for line in lines {
            let path = NSBezierPath::new();
            path.moveToPoint(at(line[0]));
            for point in &line[1..] {
                path.lineToPoint(at(*point));
            }
            path.setLineWidth(1.5);
            path.setLineCapStyle(NSLineCapStyle::Round);
            path.setLineJoinStyle(NSLineJoinStyle::Round);
            path.stroke();
        }
        objc2::runtime::Bool::YES
    });
    NSImage::imageWithSize_flipped_drawingHandler(CGSize::new(side, side), true, &draw)
}
