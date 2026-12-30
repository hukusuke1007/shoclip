//! 範囲を選ぶ画面。ディスプレイごとに、全体を覆う透明な窓を1枚ずつ出す。

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::gdk::WindowTypeHint;
use gtk::gdk::keys::constants::Escape;
use gtk::glib::Propagation;
use gtk::prelude::*;
use gtk::{Window, WindowType};
use shoclip_core::geometry::{Point, Rect, Size, near_pointer};

use super::pane::Pane;
use super::pen::{Color, Kind, Pen, Words, grown};
use super::screen::Screen;
use crate::MainThreadMarker;
use crate::desktop::raise;

/// 範囲の外側に引く線の太さ。
const LINE: f64 = 1.5;
const CROSS: &str = "crosshair";

#[derive(Debug, Clone, Copy)]
pub enum Choice {
    Region(Screen, Rect),
    Cancel,
}

type Choose = Rc<dyn Fn(Choice)>;

/// 片付けると消える。
pub struct Selection {
    areas: Vec<Rc<Area>>,
    keys: Window,
}

impl Selection {
    /// すべてのディスプレイに出す。`hint` は、離すと何が起きるかと、取り消し方。`choose` は1回だけ呼ぶ。
    #[must_use]
    pub fn show(hint: &[&str], choose: impl Fn(Choice) + 'static, mtm: MainThreadMarker) -> Self {
        let is_done = Cell::new(false);
        let choose: Choose = Rc::new(move |choice| {
            if !is_done.replace(true) {
                choose(choice);
            }
        });
        let areas = Screen::all(mtm)
            .into_iter()
            .map(|screen| Area::show(screen, hint, &choose));
        Self {
            areas: areas.collect(),
            keys: keys(choose),
        }
    }

    /// 録画している範囲は暗くしない。撮るときに除けないので、暗い幕まで動画に残る。
    pub fn spare(&self, screen: Screen, region: Rect) {
        let same = |area: &&Rc<Area>| area.screen.display == screen.display;
        for area in self.areas.iter().filter(same) {
            area.spared.borrow_mut().push(region);
        }
    }
}

impl Drop for Selection {
    fn drop(&mut self) {
        // SAFETY: この後、窓には触れない。
        unsafe { self.keys.destroy() };
    }
}

/// Esc を受け取る、見えない窓。画面を覆う窓は、キーを受け取れない。片付けると、元のアプリに入力が戻る。
fn keys(choose: Choose) -> Window {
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
    window.connect_key_press_event(move |_, event| {
        if event.keyval() == Escape {
            choose(Choice::Cancel);
        }
        Propagation::Stop
    });
    raise(&window);
    window
}

/// カーソルのそばに出す札。
struct Tag {
    lines: Vec<Words>,
    size: Size,
    is_size: bool,
}

impl Tag {
    /// 2行目は、補足の色にする。
    fn new(lines: &[&str]) -> Self {
        let is_size = lines.len() == 1;
        let kind = if is_size { Kind::Number } else { Kind::Plain };
        let lines: Vec<_> = lines
            .iter()
            .map(|line| Words::new(line, 13.0, kind))
            .collect();
        let (side, top) = Self::padding(is_size);
        let wide = lines.iter().map(|line| line.size().width);
        let tall: f64 = lines.iter().map(|line| line.size().height).sum();
        let size = Size {
            width: side.mul_add(2.0, wide.fold(0.0, f64::max)),
            height: top.mul_add(2.0, tall),
        };
        Self {
            lines,
            size,
            is_size,
        }
    }

    const fn padding(is_size: bool) -> (f64, f64) {
        if is_size { (8.0, 4.0) } else { (12.0, 8.0) }
    }

    fn place(&self, pointer: Point, screen: Size) -> Rect {
        let at = near_pointer(pointer, self.size, screen);
        Rect::new(
            at.x.round(),
            at.y.round(),
            self.size.width,
            self.size.height,
        )
    }

    fn paint(&self, pen: &Pen<'_>, place: Rect) {
        let round = if self.is_size { 6.0 } else { 8.0 };
        pen.fill(place, round, Color::DARK, 1.0);
        let (side, top) = Self::padding(self.is_size);
        let mut y = place.y + top;
        for (at, line) in self.lines.iter().enumerate() {
            let color = if at == 0 { Color::INK } else { Color::SUB };
            let x = place.x + side;
            pen.write(line, Point { x, y }, color);
            y += line.size().height;
        }
    }
}

/// 今、出しているもの。
#[derive(Default)]
struct Look {
    region: Option<Rect>,
    tag: Option<(Rc<Tag>, Rect)>,
}

impl Look {
    /// 描き直す所。
    fn areas(&self) -> impl Iterator<Item = Rect> {
        let region = self.region.map(|region| grown(region, LINE + 1.0));
        region
            .into_iter()
            .chain(self.tag.as_ref().map(|(_, place)| *place))
    }
}

struct Area {
    pane: Pane,
    screen: Screen,
    choose: Choose,
    hint: Rc<Tag>,
    look: Rc<RefCell<Look>>,
    /// 選んでいる間も、暗くしない所
    spared: Rc<RefCell<Vec<Rect>>>,
    from: Cell<Option<Point>>,
}

impl Area {
    fn show(screen: Screen, hint: &[&str], choose: &Choose) -> Rc<Self> {
        let pane = Pane::new(screen.place(screen.whole()));
        let look: Rc<RefCell<Look>> = Rc::default();
        let spared: Rc<RefCell<Vec<Rect>>> = Rc::default();
        let (shown, bright) = (look.clone(), spared.clone());
        pane.paint(move |pen| {
            let look = shown.borrow();
            let holes: Vec<_> = bright.borrow().iter().copied().chain(look.region).collect();
            pen.around(screen.whole(), &holes, Color::DIM, 0.42);
            if let Some(region) = look.region {
                let line = grown(region, LINE);
                pen.edge(line, 0.0, (Color::WHITE, 1.0), LINE);
            }
            if let Some((tag, place)) = &look.tag {
                tag.paint(pen, *place);
            }
        });
        let area = Rc::new(Self {
            pane,
            screen,
            choose: choose.clone(),
            hint: Rc::new(Tag::new(hint)),
            look,
            spared,
            from: Cell::new(None),
        });
        area.listen();
        area.pane.0.show();
        area.pane.point(Some(CROSS));
        area
    }

    fn listen(self: &Rc<Self>) {
        const LEFT: u32 = 1;
        let window = &self.pane.0;
        // 窓を片付けると、つないだ処理も消える。
        let area = Rc::downgrade(self);
        let with = move |act: &dyn Fn(&Self)| {
            if let Some(area) = area.upgrade() {
                act(&area);
            }
            Propagation::Stop
        };
        let at = |(x, y): (f64, f64)| Point { x, y };
        let on = with.clone();
        window.connect_enter_notify_event(move |_, event| {
            on(&|area| area.point(at(event.position())))
        });
        let on = with.clone();
        window.connect_leave_notify_event(move |_, _| {
            on(&|area| {
                if area.from.get().is_none() {
                    area.turn(Look::default());
                }
            })
        });
        let on = with.clone();
        window.connect_motion_notify_event(move |_, event| {
            on(&|area| match area.from.get() {
                Some(from) => area.drag(from, at(event.position())),
                None => area.point(at(event.position())),
            })
        });
        let on = with.clone();
        window.connect_button_press_event(move |_, event| {
            on(&|area| {
                if event.button() == LEFT {
                    area.from.set(Some(at(event.position())));
                    area.turn(Look::default());
                } else {
                    (area.choose)(Choice::Cancel);
                }
            })
        });
        window.connect_button_release_event(move |_, event| {
            with(&|area| {
                if event.button() == LEFT
                    && let Some(from) = area.from.take()
                {
                    area.release(from, at(event.position()));
                }
            })
        });
    }

    fn release(&self, from: Point, to: Point) {
        let region = Rect::dragged(from, to, self.screen.size);
        if region.is_click() {
            // 押しただけなら、選び直せるように初めの状態へ戻す。
            self.point(to);
        } else {
            (self.choose)(Choice::Region(self.screen, region));
        }
    }

    /// 引く前の案内を、カーソルに付ける。
    fn point(&self, at: Point) {
        if self.from.get().is_none() {
            let place = self.hint.place(at, self.screen.size);
            self.turn(Look {
                region: None,
                tag: Some((self.hint.clone(), place)),
            });
        }
    }

    fn drag(&self, from: Point, to: Point) {
        let region = Rect::dragged(from, to, self.screen.size);
        let tag = Tag::new(&[&region.label()]);
        let place = tag.place(to, self.screen.size);
        self.turn(Look {
            region: Some(region),
            tag: Some((Rc::new(tag), place)),
        });
    }

    fn turn(&self, look: Look) {
        let old = self.look.replace(look);
        for area in old.areas().chain(self.look.borrow().areas()) {
            self.pane.redraw(area);
        }
    }
}
