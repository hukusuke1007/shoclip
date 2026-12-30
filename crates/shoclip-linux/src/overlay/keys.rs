//! キーを受け取る、見えない窓。画面に重ねる窓は、キーを受け取れない。

use gtk::gdk::WindowTypeHint;
pub use gtk::gdk::keys::{Key, constants as key};
use gtk::glib::Propagation;
use gtk::prelude::*;
use gtk::{Window, WindowType};

use crate::MainThreadMarker;
use crate::desktop::raise;

/// 出している間は、使っているアプリにキーが届かない。片付けると、元のアプリに入力が戻る。
pub struct Keys(Window);

impl Keys {
    /// `on` には、キーと、押されたか（離されたなら `false`）を渡す。
    #[must_use]
    pub fn catch(on: impl Fn(Key, bool) + Clone + 'static, _: MainThreadMarker) -> Self {
        let window = Window::new(WindowType::Toplevel);
        window.set_title("ShoClip");
        window.set_decorated(false);
        window.set_skip_taskbar_hint(true);
        window.set_skip_pager_hint(true);
        window.set_type_hint(WindowTypeHint::Utility);
        window.set_app_paintable(true);
        if let Some(screen) = GtkWindowExt::screen(&window) {
            window.set_visual(screen.rgba_visual().as_ref());
        }
        window.set_default_size(1, 1);
        window.connect_draw(|_, _| Propagation::Stop);
        let pressed = on.clone();
        window.connect_key_press_event(move |_, event| {
            pressed(event.keyval(), true);
            Propagation::Stop
        });
        window.connect_key_release_event(move |_, event| {
            on(event.keyval(), false);
            Propagation::Stop
        });
        raise(&window);
        Self(window)
    }
}

impl Drop for Keys {
    fn drop(&mut self) {
        // SAFETY: この後、窓には触れない。
        unsafe { self.0.destroy() };
    }
}
