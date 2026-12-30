//! 知らせの写真を、ほかのアプリへドラッグする。

use std::cell::Cell;
use std::rc::Rc;

use gtk::cairo::{Context, Format, ImageSurface};
use gtk::gdk::{DragAction, Event};
use gtk::glib::Propagation;
use gtk::prelude::*;
use gtk::{DestDefaults, TargetEntry, TargetFlags, TargetList};
use shoclip_core::geometry::{Point, Rect};

use super::crab::OPEN;
use super::hud::{self, Press};
use super::pen::{Pen, fitted};
use crate::clipboard::{FILES, uris};

/// 運んでいる写真の、幅の上限。
const WIDEST: f64 = 204.0;

#[derive(Default)]
pub(super) struct State {
    is_going: Cell<bool>,
    /// カニが受け取ったか、どこにも渡せなかったか
    is_back: Cell<bool>,
}

impl State {
    pub fn is_going(&self) -> bool {
        self.is_going.get()
    }
}

/// 渡す形。写すだけにする。移すのを許すと、「ファイル」に落としたときに元のファイルが動く。
fn targets() -> [TargetEntry; 1] {
    [TargetEntry::new(FILES, TargetFlags::empty(), 0)]
}

/// 運び始める。`at` は、つかんだ所。
pub(super) fn begin(state: &hud::State, event: &Event, at: Point) {
    let (x, y) = (at.x.round(), at.y.round());
    #[allow(clippy::cast_possible_truncation)]
    let started = state.pane.0.drag_begin_with_coordinates(
        &TargetList::new(&targets()),
        DragAction::COPY,
        1,
        Some(event),
        x as i32,
        y as i32,
    );
    let Some(context) = started else { return };
    if let Some(Some(icon)) = state.card(|card| card.photo.as_ref().and_then(icon)) {
        context.drag_set_icon_surface(&icon);
    }
    state.drag.is_going.set(true);
    state.drag.is_back.set(false);
    (state.tell)(Press::Taken);
    state.change(|card| {
        card.is_given = true;
        card.angle = OPEN;
    });
    state.catch();
}

/// 運んでいる間の絵。カーソルを、下の端の真ん中に合わせる。
fn icon(photo: &ImageSurface) -> Option<ImageSurface> {
    let place = fitted(photo, Rect::new(0.0, 0.0, WIDEST, WIDEST));
    #[allow(clippy::cast_possible_truncation)]
    let side = |side: f64| side.ceil() as i32;
    let icon = ImageSurface::create(Format::ARgb32, side(place.width), side(place.height)).ok()?;
    let context = Context::new(&icon).ok()?;
    let whole = Rect::new(0.0, 0.0, place.width, place.height);
    let pen = Pen(&context);
    pen.round(whole, 8.0);
    pen.inside(|| pen.picture(photo, whole, 0.9));
    icon.set_device_offset(-place.width / 2.0, -place.height * 0.8);
    Some(icon)
}

/// 渡すところと、カニに戻すところ。
pub(super) fn listen(state: &Rc<hud::State>) {
    let window = &state.pane.0;
    window.drag_dest_set(DestDefaults::empty(), &targets(), DragAction::COPY);
    let of = Rc::downgrade(state);
    window.connect_drag_data_get(move |_, _, selection, _, _| {
        let files = of
            .upgrade()
            .and_then(|state| state.card(|card| uris(&card.files)));
        if let Some(files) = files {
            selection.set(&selection.target(), 8, &files);
        }
    });

    let of = Rc::downgrade(state);
    window.connect_drag_motion(move |_, context, _, _, time| {
        let Some(state) = of.upgrade().filter(|state| state.drag.is_going()) else {
            return false;
        };
        context.drag_status(DragAction::COPY, time);
        turn(&state, true);
        true
    });
    let of = Rc::downgrade(state);
    window.connect_drag_leave(move |_, _, _| {
        if let Some(state) = of.upgrade() {
            turn(&state, false);
        }
    });
    let of = Rc::downgrade(state);
    window.connect_drag_drop(move |_, context, _, _, time| {
        let Some(state) = of.upgrade().filter(|state| state.drag.is_going()) else {
            return false;
        };
        state.drag.is_back.set(true);
        context.drag_finish(true, false, time);
        true
    });

    let of = Rc::downgrade(state);
    window.connect_drag_failed(move |_, _, _| {
        if let Some(state) = of.upgrade() {
            state.drag.is_back.set(true);
        }
        // 元の場所へ戻っていく動きは付けない。写真は、すぐカニの手元に出る。
        Propagation::Stop
    });
    let of = Rc::downgrade(state);
    window.connect_drag_end(move |_, _| {
        let Some(state) = of.upgrade() else { return };
        state.drag.is_going.set(false);
        if state.drag.is_back.get() {
            state.change(|card| {
                card.is_given = false;
                card.is_over = false;
                card.angle = 0.0;
            });
            state.catch();
            (state.tell)(Press::Returned);
        } else {
            (state.tell)(Press::Given);
        }
    });
}

/// 戻せる範囲に入ったら、囲みを出し、カニのハサミを閉じる。
fn turn(state: &hud::State, is_over: bool) {
    state.change(|card| {
        if card.is_given && card.is_over != is_over {
            card.is_over = is_over;
            card.angle = if is_over { 0.0 } else { OPEN };
        }
    });
}
