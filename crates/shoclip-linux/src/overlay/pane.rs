//! 重ねて出す窓。

use gdkx11::X11Window;
use gtk::cairo::{Operator, RectangleInt, Region};
use gtk::gdk::{Atom, Cursor, EventMask, WindowTypeHint, property_delete};
use gtk::glib::Propagation;
use gtk::prelude::*;
use gtk::{Window, WindowType};
use shoclip_core::geometry::{Rect, Side};

use super::pen::Pen;

/// 使っているアプリからフォーカスを奪わない。片付けると消える。
pub(super) struct Pane(pub Window);

#[allow(clippy::cast_possible_truncation)]
fn whole(value: f64) -> i32 {
    value.round() as i32
}

impl Pane {
    pub fn new(place: Rect) -> Self {
        let window = Window::new(WindowType::Popup);
        window.set_app_paintable(true);
        if let Some(screen) = GtkWindowExt::screen(&window) {
            window.set_visual(screen.rgba_visual().as_ref());
        }
        window.set_accept_focus(false);
        window.set_type_hint(WindowTypeHint::Notification);
        window.add_events(
            EventMask::POINTER_MOTION_MASK
                | EventMask::BUTTON_PRESS_MASK
                | EventMask::BUTTON_RELEASE_MASK
                | EventMask::ENTER_NOTIFY_MASK
                | EventMask::LEAVE_NOTIFY_MASK,
        );
        let pane = Self(window);
        pane.put(place);
        pane.draw_alone();
        pane
    }

    /// 1コマごとに GNOME と描く時機を合わせるのを、やめる。
    ///
    /// GNOME は、ウインドウマネージャーを通さない窓の1コマ目を、見落とすことがある。見落とすと、窓を画面に出さないか、
    /// 描き終えた返事をしない。GTK は返事が来るまで次を描かないので、出ないまま、または止まったままになる。
    fn draw_alone(&self) {
        self.0.realize();
        if let Some(window) = self.0.window() {
            // 窓を出す前に消せば、GNOME は時機を合わせない。
            property_delete(&window, &Atom::intern("_NET_WM_SYNC_REQUEST_COUNTER"));
            if let Some(window) = window.downcast_ref::<X11Window>() {
                window.set_frame_sync_enabled(false);
            }
        }
    }

    pub fn put(&self, place: Rect) {
        self.0.move_(whole(place.x), whole(place.y));
        self.0
            .resize(whole(place.width).max(1), whole(place.height).max(1));
    }

    /// 描き方を決める。描くたびに、初めは透明にする。
    pub fn paint(&self, paint: impl Fn(&Pen<'_>) + 'static) {
        self.0.connect_draw(move |_, context| {
            context.set_operator(Operator::Clear);
            let _ = context.paint();
            context.set_operator(Operator::Over);
            paint(&Pen(context));
            Propagation::Stop
        });
    }

    /// `areas` だけでマウスを受け取り、ほかは下のアプリに通す。
    pub fn catch(&self, areas: &[Rect]) {
        let areas: Vec<_> = areas
            .iter()
            .map(|area| {
                let (x, y) = (whole(area.x), whole(area.y));
                let (width, height) = (whole(area.width), whole(area.height));
                RectangleInt::new(x, y, width, height)
            })
            .collect();
        self.0
            .input_shape_combine_region(Some(&Region::create_rectangles(&areas)));
    }

    /// `area` だけを描き直す。
    pub fn redraw(&self, area: Rect) {
        let (left, top) = (area.x.floor(), area.y.floor());
        let (right, bottom) = (area.right().ceil(), area.bottom().ceil());
        let size = (whole(right - left), whole(bottom - top));
        self.0
            .queue_draw_area(whole(left), whole(top), size.0, size.1);
    }

    /// カーソルの形を、CSS と同じ名前で決める。
    pub fn point(&self, name: Option<&str>) {
        if let Some(window) = self.0.window() {
            let cursor = name.and_then(|name| Cursor::from_name(&window.display(), name));
            window.set_cursor(cursor.as_ref());
        }
    }
}

impl Drop for Pane {
    fn drop(&mut self) {
        // SAFETY: この後、窓には触れない。
        unsafe { self.0.destroy() };
    }
}

/// `side` をつかんで大きさを変えられることを示すカーソル。
pub(super) const fn arrow_for(side: Side) -> &'static str {
    match (side.x, side.y) {
        (..0, ..0) => "nw-resize",
        (0, ..0) => "n-resize",
        (1.., ..0) => "ne-resize",
        (..0, 0) => "w-resize",
        (0.., 0) => "e-resize",
        (..0, 1..) => "sw-resize",
        (0, 1..) => "s-resize",
        (1.., 1..) => "se-resize",
    }
}
