//! 範囲のそばに出すもの。録画中は時間と停止ボタン（`bar.rs`）、止めた後は知らせ（`card.rs`）を出す。

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use gtk::gdk::{Event, EventButton, EventMotion};
use gtk::glib::Propagation;
use gtk::prelude::*;
use shoclip_core::geometry::{Point, Rect, Side, Size, apart, beside, opposite};

use super::bar::Bar;
use super::cancel::Cancel;
use super::card::{BIG, Card};
use super::crab;
use super::drag;
use super::pane::{Pane, arrow_for};
use super::pen::grown;
use super::pointed::{Pointed, SLIP};
use super::screen::{Screen, moved};
use crate::MainThreadMarker;
use crate::monitors;
use crate::pixels::Image;

/// 写真を大きくしたときに、画面の幅と高さに占める割合の上限。
const MOST: f64 = 0.8;
/// 停止ボタンを、撮影範囲から離す幅。赤い枠の、つかめる所を空ける。
const CLEAR: f64 = 11.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Press {
    Stop,
    /// 録画を中断し、撮った分を捨てる
    Cancel,
    /// 撮影範囲、または知らせの写真の角をつかんだ
    Grab,
    /// つかんだ所から、これだけ動かした
    Carry(Point),
    /// 撮影範囲の端を、つかんだ所から、これだけ動かした
    Stretch(Side, Point),
    /// 写真の辺か角を、つかんだ所から、これだけ動かした
    Size(Side, Point),
    /// つかんでいた端か角を放した
    Release,
    /// 写真の大きさを、これだけの割合で変える
    Zoom(f64),
    /// 写真を大きくする、または元の大きさに戻す
    Grow,
    /// マウスが載った、または離れた
    Over,
    Close,
    Reveal,
    /// 再生、または一時停止
    Play,
    /// 再生の位置を変える。全体の中の 0 から 1
    Seek(f64),
    SaveElsewhere,
    /// ゴミ箱に入れる
    Trash,
    /// 写真をつかんで、運び始めた
    Taken,
    /// 写真を、ほかのアプリに渡し終えた
    Given,
    /// 渡さずに、カニに返した
    Returned,
}

pub enum Content<'a> {
    Recording {
        time: &'a str,
        /// 停止ボタンの文字
        stop: &'a str,
        /// 範囲を動かす取っ手の案内
        carry: &'a str,
    },
    /// 録画を中断するボタン。停止ボタンと押し間違えないように、別の窓で、範囲の反対の端に出す
    Cancel {
        /// ボタンの文字
        title: &'a str,
        /// 案内
        tip: &'a str,
    },
    Message(Message<'a>),
}

/// 再生できるもの。
#[derive(Clone, Copy)]
pub struct Film<'a> {
    /// 動画の長さ
    pub seconds: Option<f64>,
    /// 「再生」と「一時停止」の名前
    pub play: &'a str,
    pub pause: &'a str,
    /// 「大きくする」と「元の大きさに戻す」の名前
    pub grow: &'a str,
    pub shrink: &'a str,
}

/// 止めた後の知らせ。
#[derive(Default)]
pub struct Message<'a> {
    pub thumbnail: Option<&'a Image>,
    /// 再生できるもの
    pub film: Option<Film<'a>>,
    /// 写真をドラッグしたときに渡すもの
    pub files: &'a [PathBuf],
    /// ドラッグできることの案内
    pub tip: &'a str,
    /// 写真に載せる札の文。`None` なら、札を出さない
    pub title: Option<&'a str>,
    pub mood: Mood,
    /// 進み具合。0 から 1
    pub progress: Option<f64>,
    /// 「フォルダで表示」の名前。`None` なら、ボタンを出さない
    pub reveal: Option<&'a str>,
    /// 「ゴミ箱に入れる」の名前。`None` なら、ボタンを出さない
    pub trash: Option<&'a str>,
    /// 閉じるボタンの名前。`None` なら、ボタンを出さない
    pub close: Option<&'a str>,
    /// 保存できていて、閉じてもファイルが残るか
    pub is_saved: bool,
    /// カニの右に置くボタン
    pub button: Option<(&'a str, Press)>,
}

/// カニの様子。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Done,
    /// 処理中。ハサミを揺らす
    Busy,
    Sad,
}

/// 窓の場所。
#[derive(Debug, Clone, Copy)]
pub struct Spot {
    place: Rect,
    /// 窓のあるディスプレイの、上のバーと Dock を除いた所
    area: Rect,
}

/// マウスで使う所。
pub(super) struct Part {
    place: Rect,
    what: What,
    tip: String,
}

impl Part {
    pub fn new(place: Rect, what: What, tip: &str) -> Self {
        Self {
            place,
            what,
            tip: tip.to_owned(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum What {
    Tell(Press),
    /// 撮影範囲を動かす取っ手
    Carry,
    /// 知らせの写真
    Photo,
    /// 再生の位置
    Slider,
    /// つかむと、窓が動く所
    Body,
}

enum Face {
    Bar(Bar),
    Cancel(Cancel),
    Card(Box<Card>),
}

impl Face {
    fn size(&self) -> Size {
        match self {
            Self::Bar(bar) => bar.size(),
            Self::Cancel(cancel) => cancel.size(),
            Self::Card(card) => card.size(),
        }
    }

    fn parts(&self, size: Size) -> Vec<Part> {
        match self {
            Self::Bar(bar) => bar.parts(),
            Self::Cancel(cancel) => cancel.parts(size),
            Self::Card(card) => card.parts(size),
        }
    }
}

/// つかんでいるもの。
#[derive(Clone, Copy)]
enum Held {
    Press(What),
    /// つかんだときの、マウスと窓の位置
    Window(Point, Rect),
    Region(Point),
    Side(Point, Side),
    Photo(Point),
    Slider,
}

pub(super) struct State {
    pub pane: Pane,
    face: RefCell<Face>,
    pub tell: Rc<dyn Fn(Press)>,
    place: Cell<Rect>,
    hover: Cell<Option<What>>,
    held: Cell<Option<Held>>,
    /// 利用者が動かしたか
    has_moved: Cell<bool>,
    /// マウスが載っている
    has_mouse: Cell<bool>,
    pointed: Rc<Pointed>,
    /// 撮影範囲に重なるので、出さない
    is_covered: Cell<bool>,
    /// 画像を撮る間、隠している
    is_aside: Cell<bool>,
    pub drag: drag::State,
}

/// 出す所。
#[derive(Clone, Copy)]
pub enum Place<'a> {
    /// 範囲の右端。利用者が動かした先があれば、そこ
    Beside(Option<Spot>),
    /// 渡した停止ボタンと同じ高さの、範囲の左端
    Opposite(&'a Hud),
}

/// つかむと動かせる。片付けると消える。
pub struct Hud(Rc<State>);

impl Hud {
    /// `region` のそばの、`at` に出す。利用者が動かした先でなければ、`others` と重ならない所にずらす。
    #[must_use]
    pub fn show(
        screen: &Screen,
        region: Rect,
        at: Place<'_>,
        others: &[&Self],
        content: &Content<'_>,
        press: Rc<dyn Fn(Press)>,
        _: MainThreadMarker,
    ) -> Self {
        let face = match content {
            Content::Recording { time, stop, carry } => Face::Bar(Bar::new(time, stop, carry)),
            Content::Cancel { title, tip } => Face::Cancel(Cancel::new(title, tip)),
            Content::Message(message) => Face::Card(Box::new(Card::new(message, screen.scale))),
        };
        let size = face.size();
        let area = screen.place(screen.area);
        let whole = screen.place(region);
        let (Point { x, y }, spot) = match at {
            Place::Beside(spot) => (beside(whole, size, area), spot),
            Place::Opposite(bar) => {
                let bar = bar.0.place.get();
                let place = Rect::new(0.0, bar.y, size.width, size.height);
                let x = opposite(whole, place, bar, area);
                (Point { x, y: bar.y }, None)
            }
        };
        let near = Rect::new(x, y, size.width, size.height);
        // 動かした先のディスプレイが、抜かれていることがある。
        let has = |spot: &Spot| monitors::all().iter().any(|one| one.area == spot.area);
        let place = if let Some(Spot { place, area }) = spot.filter(has) {
            // 大きさが違っても、右上の角を揃える。
            let (x, y) = (place.right() - size.width, place.y);
            within(Rect { x, y, ..near }, area)
        } else {
            let mut others: Vec<_> = others.iter().map(|one| one.0.place.get()).collect();
            if !matches!(face, Face::Card(_)) {
                others.push(grown(whole, CLEAR));
            }
            let Point { x, y } = apart(near, &others, area);
            Rect { x, y, ..near }
        };
        let state = Rc::new(State {
            pane: Pane::new(place),
            face: RefCell::new(face),
            tell: press,
            place: Cell::new(place),
            hover: Cell::new(None),
            held: Cell::new(None),
            has_moved: Cell::new(false),
            has_mouse: Cell::new(false),
            pointed: Rc::default(),
            is_covered: Cell::new(false),
            is_aside: Cell::new(false),
            drag: drag::State::default(),
        });
        let shown = Rc::downgrade(&state);
        state.pane.paint(move |pen| {
            let Some(state) = shown.upgrade() else { return };
            let (size, hover) = (state.size(), state.hover.get());
            match &*state.face.borrow() {
                Face::Bar(bar) => bar.paint(pen, size, hover),
                Face::Cancel(cancel) => cancel.paint(pen, size, hover),
                Face::Card(card) => card.paint(pen, size, hover),
            }
        });
        state.listen();
        drag::listen(&state);
        state.catch();
        let hud = Self(state);
        match (at, content) {
            (_, Content::Message(_)) => hud.0.pane.0.show(),
            (Place::Beside(_), _) => hud.keep_off(screen, region),
            (Place::Opposite(bar), _) => hud.keep_with(bar, screen, region),
        }
        hud
    }

    /// 今の場所。
    #[must_use]
    pub fn spot(&self) -> Option<Spot> {
        let place = self.0.place.get();
        let monitors = monitors::all();
        let holds = |monitor: &&monitors::Monitor| {
            let (x, y) = (place.x + place.width / 2.0, place.y + place.height / 2.0);
            let area = monitor.place;
            (area.x..area.right()).contains(&x) && (area.y..area.bottom()).contains(&y)
        };
        let area = monitors.iter().find(holds).or(monitors.first())?.area;
        Some(Spot { place, area })
    }

    /// 利用者が動かしていれば、その場所。
    #[must_use]
    pub fn chosen_spot(&self) -> Option<Spot> {
        self.spot().filter(|_| self.0.has_moved.get())
    }

    /// `from` から `by` だけ離れた所へ動かす。画面の外には出さない。
    pub fn carry(&self, from: Spot, by: Point) {
        self.0.put(within(moved(from.place, by.x, by.y), from.area));
    }

    /// `from` から `down` だけ下げ、横は `region` の左端に揃え直す。`bar` とは離す。
    pub fn follow(&self, screen: &Screen, region: Rect, bar: &Self, from: Spot, down: f64) {
        let place = within(moved(from.place, 0.0, down), from.area);
        let (whole, area) = (screen.place(region), screen.place(screen.area));
        let x = opposite(whole, place, bar.0.place.get(), area);
        self.0.put(Rect { x, ..place });
        self.keep_with(bar, screen, region);
    }

    /// `bar` が隠れている間も隠す。録画をやめるボタンだけが見えていると、止めるつもりで押してしまう。
    fn keep_with(&self, bar: &Self, screen: &Screen, region: Rect) {
        self.keep_off(screen, region);
        if bar.0.is_covered.get() {
            self.0.is_covered.set(true);
            self.0.show_or_hide();
        }
    }

    /// 停止ボタンが撮影範囲に重なるなら、隠す。録画に映ってしまう。止めるのは、上のバーのメニューでできる。
    pub fn keep_off(&self, screen: &Screen, region: Rect) {
        let (place, region) = (self.0.place.get(), screen.place(region));
        let is_apart = place.x >= region.right()
            || place.right() <= region.x
            || place.y >= region.bottom()
            || place.bottom() <= region.y;
        self.0.is_covered.set(!is_apart);
        self.0.show_or_hide();
    }

    /// 画像に映らないように、撮る間だけ隠す。
    pub fn step_aside(&self, is_aside: bool) {
        self.0.is_aside.set(is_aside);
        self.0.show_or_hide();
    }

    /// 写真の `side` の辺か角を、`from` のときから `by` だけ動かした大きさにする。向かい側は動かさない。
    pub fn size(&self, from: Spot, side: Side, by: Point) {
        let Some(shape) = self.shape() else { return };
        let (place, area) = (from.place, from.area);
        let slope = shape.slope();
        let (x, y) = (f64::from(side.x) * by.x, f64::from(side.y) * by.y);
        let wider = match side {
            Side { y: 0, .. } => x,
            Side { x: 0, .. } => y / slope,
            // 縦と横のどちらに動かしても、対角線の上を動いた分にする。
            _ => (x + y * slope) / slope.mul_add(slope, 1.0),
        };
        let new = shape.size(place.width + wider, area);
        let x = match side.x {
            ..0 => place.width - new.width,
            0 => (place.width - new.width) / 2.0,
            1.. => 0.0,
        };
        // 横の辺なら、上の端を揃える。
        let y = if side.y < 0 {
            place.height - new.height
        } else {
            0.0
        };
        self.fit(place.x + x, place.y + y, new, area);
    }

    /// 写真の大きさを、真ん中から `by` の割合だけ変える。
    pub fn zoom(&self, by: f64) {
        let (Some(shape), Some(Spot { place, area })) = (self.shape(), self.spot()) else {
            return;
        };
        let new = shape.size(place.width * (1.0 + by), area);
        let x = place.x + (place.width - new.width) / 2.0;
        let y = place.y + (place.height - new.height) / 2.0;
        self.fit(x, y, new, area);
    }

    /// 写真を大きくする。大きければ、元の大きさに戻す。続けて押せるように、右下の角は動かさない。
    pub fn grow(&self) {
        let (Some(shape), Some(Spot { place, area })) = (self.shape(), self.spot()) else {
            return;
        };
        let width = if shape.is_big(place.width) {
            shape.photo.width
        } else {
            BIG
        };
        let most = Rect::new(0.0, 0.0, area.width * MOST, area.height * MOST);
        let new = shape.size(width, most);
        let (x, y) = (place.right() - new.width, place.bottom() - new.height);
        self.fit(x, y, new, area);
    }

    fn shape(&self) -> Option<Shape> {
        match &*self.0.face.borrow() {
            Face::Card(card) if card.show.is_some() => Some(Shape {
                photo: card.photo(),
                around: Card::around(),
                rest: card.rest(),
                least: card.least(),
            }),
            _ => None,
        }
    }

    fn fit(&self, x: f64, y: f64, size: Size, area: Rect) {
        let place = Rect::new(x, y, size.width, size.height);
        self.0.put(within(place, area));
        self.0.catch();
        // ほかの知らせに隠れないようにする。
        if let Some(window) = self.0.pane.0.window() {
            window.raise();
        }
        // 縮小画像のままでは、大きくするとぼやける。
        if let Some(player) = self.player() {
            player.load(&self.0.redraws());
        }
    }

    pub fn set_time(&self, time: &str) {
        if let Face::Bar(bar) = &mut *self.0.face.borrow_mut() {
            bar.set_time(time);
        }
        self.0.pane.0.queue_draw();
    }

    pub fn set_progress(&self, progress: f64) {
        self.0.change(|card| {
            if card.progress.is_some() {
                card.progress = Some(progress);
            }
        });
    }

    /// 処理中のカニのハサミを揺らす。`at` は、1回りの中の 0 から 1。
    pub fn nip(&self, at: f64) {
        self.0.change(|card| {
            if card.progress.is_some() {
                card.angle = crab::nip(at);
            }
        });
    }

    fn player(&self) -> Option<Rc<super::player::Player>> {
        match &*self.0.face.borrow() {
            Face::Card(card) => card.show.as_ref().map(|show| show.player.clone()),
            _ => None,
        }
    }

    /// 再生する、または一時停止する。
    pub fn play(&self) {
        if let Some(player) = self.player() {
            player.toggle(&self.0.redraws());
        }
    }

    pub fn pause(&self) {
        if let Some(player) = self.player() {
            player.pause();
            self.0.pane.0.queue_draw();
        }
    }

    pub fn seek(&self, to: f64) {
        if let Some(player) = self.player() {
            player.seek(to, &self.0.redraws());
        }
    }

    /// マウスを載せているか、ドラッグしているか。使っている途中で消さない。
    #[must_use]
    pub fn is_used(&self) -> bool {
        self.0.drag.is_going() || self.0.held.get().is_some() || self.has_mouse()
    }

    /// マウスが載っていれば、最後に動いてからの長さ。載せたまま、別のアプリを使っていることもある。停止ボタンは、
    /// 押すだけのことが多いので、載せて止めるまで数えない。
    #[must_use]
    pub fn since_pointed(&self) -> Option<Duration> {
        let pointed = &self.0.pointed;
        match &*self.0.face.borrow() {
            Face::Card(_) => pointed.since(),
            _ if self.0.held.get().is_some() => None,
            _ => pointed.since_put(),
        }
    }

    /// マウスが載っているか。
    #[must_use]
    pub fn has_mouse(&self) -> bool {
        self.0.has_mouse.get()
    }
}

impl State {
    fn size(&self) -> Size {
        let Rect { width, height, .. } = self.place.get();
        Size { width, height }
    }

    fn put(&self, place: Rect) {
        self.place.set(place);
        self.pane.put(place);
        self.pane.0.queue_draw();
    }

    fn show_or_hide(&self) {
        if self.is_covered.get() || self.is_aside.get() {
            self.has_mouse.set(false);
            self.pointed.leave();
            self.pane.0.hide();
        } else {
            self.pane.0.show();
        }
    }

    /// 透明な所では、下のアプリを操作できるようにする。運んでいる写真を戻すときは、全体で受け取る。
    pub fn catch(&self) {
        let size = self.size();
        let areas = match &*self.face.borrow() {
            Face::Card(card) if !card.is_given => {
                card.parts(size).iter().map(|part| part.place).collect()
            }
            _ => vec![Rect::new(0.0, 0.0, size.width, size.height)],
        };
        self.pane.catch(&areas);
    }

    pub fn change(&self, change: impl FnOnce(&mut Card)) {
        if let Face::Card(card) = &mut *self.face.borrow_mut() {
            change(card);
        }
        self.pane.0.queue_draw();
    }

    pub fn card<T>(&self, look: impl FnOnce(&Card) -> T) -> Option<T> {
        match &*self.face.borrow() {
            Face::Card(card) => Some(look(card)),
            _ => None,
        }
    }

    fn redraws(&self) -> Rc<dyn Fn()> {
        let window = self.pane.0.downgrade();
        Rc::new(move || {
            if let Some(window) = window.upgrade() {
                window.queue_draw();
            }
        })
    }

    fn listen(self: &Rc<Self>) {
        let state = Rc::downgrade(self);
        let on = move |act: &dyn Fn(&Self)| {
            if let Some(state) = state.upgrade() {
                act(&state);
            }
            Propagation::Stop
        };
        let window = &self.pane.0;
        let with = on.clone();
        window.connect_enter_notify_event(move |_, event| {
            with(&|state| state.point(place_of(event.position())))
        });
        let with = on.clone();
        window.connect_leave_notify_event(move |_, _| with(&Self::leave));
        let with = on.clone();
        window.connect_motion_notify_event(move |_, event| with(&|state| state.moved(event)));
        let with = on.clone();
        window.connect_button_press_event(move |_, event| with(&|state| state.pressed(event)));
        window.connect_button_release_event(move |_, event| on(&|state| state.released(event)));
    }

    /// `at` にあるもの。
    fn part(&self, at: Point) -> Option<(What, String)> {
        let parts = self.face.borrow().parts(self.size());
        let part = parts.into_iter().find(|part| {
            let area = part.place;
            (area.x..area.right()).contains(&at.x) && (area.y..area.bottom()).contains(&at.y)
        })?;
        Some((part.what, part.tip))
    }

    fn side(&self, at: Point) -> Option<Side> {
        self.card(|card| card.side(self.size(), at)).flatten()
    }

    /// カーソル、載せたときの色、案内を、`at` に合わせる。
    fn point(&self, at: Point) {
        if !self.has_mouse.replace(true) {
            (self.tell)(Press::Over);
        }
        let part = self.part(at);
        let what = part.as_ref().map(|(what, _)| *what);
        let side = self.side(at).filter(|_| what == Some(What::Photo));
        self.pane.point(match (what, side) {
            (_, Some(side)) => Some(arrow_for(side)),
            (Some(What::Tell(_) | What::Slider), _) => Some("pointer"),
            (Some(_), _) => Some("grab"),
            (None, _) => None,
        });
        if self.hover.replace(what) != what {
            let tip = part.map(|(_, tip)| tip).filter(|tip| !tip.is_empty());
            self.pane.0.set_tooltip_text(tip.as_deref());
            self.pane.0.queue_draw();
        }
    }

    fn leave(&self) {
        if self.held.get().is_some() {
            return;
        }
        self.has_mouse.set(false);
        self.pointed.leave();
        if self.hover.take().is_some() {
            self.pane.0.queue_draw();
        }
        (self.tell)(Press::Over);
    }

    fn pressed(&self, event: &EventButton) {
        let (at, now) = (place_of(event.position()), place_of(event.root()));
        let Some((what, _)) = self.part(at).filter(|_| event.button() == 1) else {
            return;
        };
        let held = match what {
            What::Tell(_) => Held::Press(what),
            What::Carry => {
                (self.tell)(Press::Grab);
                Held::Region(now)
            }
            What::Photo => {
                if let Some(side) = self.side(at) {
                    (self.tell)(Press::Grab);
                    Held::Side(now, side)
                } else {
                    Held::Photo(now)
                }
            }
            What::Slider => {
                self.slide(at);
                Held::Slider
            }
            What::Body => Held::Window(now, self.place.get()),
        };
        self.held.set(Some(held));
        if matches!(held, Held::Window(..) | Held::Region(_)) {
            self.pane.point(Some("grabbing"));
        }
    }

    fn slide(&self, at: Point) {
        if let Some(to) = self.card(|card| card.slide(self.size(), at.x)) {
            (self.tell)(Press::Seek(to));
        }
    }

    /// 窓が動いても狂わないように、画面でのマウスの位置から測る。
    fn moved(&self, event: &EventMotion) {
        let (at, now) = (place_of(event.position()), place_of(event.root()));
        let by = |from: Point| Point {
            x: now.x - from.x,
            y: now.y - from.y,
        };
        if self.pointed.touch(now) {
            (self.tell)(Press::Over);
            if !matches!(&*self.face.borrow(), Face::Card(_)) {
                self.pointed.wait(&self.tell);
            }
        }
        match self.held.get() {
            None => self.point(at),
            Some(Held::Press(_)) => {}
            Some(Held::Window(from, place)) => {
                let by = by(from);
                self.has_moved.set(true);
                self.put(moved(place, by.x, by.y));
            }
            Some(Held::Region(from)) => (self.tell)(Press::Carry(by(from))),
            Some(Held::Side(from, side)) => (self.tell)(Press::Size(side, by(from))),
            Some(Held::Slider) => self.slide(at),
            // 押しただけのつもりでも、少しは動く。
            Some(Held::Photo(from)) => {
                let by = by(from);
                if by.x.hypot(by.y) > SLIP {
                    self.held.set(None);
                    let event: &Event = event;
                    drag::begin(self, event, at);
                }
            }
        }
    }

    fn released(&self, event: &EventButton) {
        let at = place_of(event.position());
        if !matches!(&*self.face.borrow(), Face::Card(_)) {
            // 動かした後も載っているので、また載せ直すまで数えない。
            self.pointed.leave();
        }
        match self.held.take() {
            Some(Held::Press(what)) => {
                if let (What::Tell(press), Some((now, _))) = (what, self.part(at))
                    && now == what
                {
                    (self.tell)(press);
                }
            }
            Some(Held::Side(..)) => (self.tell)(Press::Release),
            Some(Held::Photo(_)) if self.card(|card| card.show.is_some()) == Some(true) => {
                (self.tell)(Press::Play);
            }
            _ => {}
        }
        self.point(at);
    }
}

fn place_of((x, y): (f64, f64)) -> Point {
    Point { x, y }
}

/// 写真の大きさを変えたときの、知らせの大きさの決め方。幅は、写真の幅と同じ。
struct Shape {
    /// 元の大きさ
    photo: Size,
    /// 写真のまわりの縁の、両側を合わせた幅
    around: f64,
    /// 写真の上と下にあるものの高さ
    rest: f64,
    /// いちばん小さい幅
    least: f64,
}

impl Shape {
    fn is_big(&self, width: f64) -> bool {
        width > self.photo.width + 1.0
    }

    /// 幅が1増えると、高さが増える分。
    fn slope(&self) -> f64 {
        (self.photo.height - self.around) / (self.photo.width - self.around)
    }

    /// 幅を `width` に近づけたときの大きさ。`area` に収まる。
    fn size(&self, width: f64, area: Rect) -> Size {
        let slope = self.slope();
        let tallest = (area.height - self.rest - self.around) / slope + self.around;
        let most = area.width.min(tallest).floor().max(self.least);
        let width = width.round().clamp(self.least, most);
        let photo = (width - self.around).mul_add(slope, self.around);
        Size {
            width,
            height: photo.round() + self.rest,
        }
    }
}

/// `place` を `area` に収める。
fn within(place: Rect, area: Rect) -> Rect {
    let fit = |at: f64, side: f64, start: f64, long: f64| at.min(start + long - side).max(start);
    Rect {
        x: fit(place.x, place.width, area.x, area.width),
        y: fit(place.y, place.height, area.y, area.height),
        ..place
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_is_pushed_back_onto_the_display() {
        let area = Rect::new(-1440.0, 50.0, 1440.0, 800.0);
        let put = |x, y| {
            let at = within(Rect::new(x, y, 500.0, 100.0), area);
            (at.x, at.y)
        };
        assert_eq!(put(-1000.0, 300.0), (-1000.0, 300.0));
        assert_eq!(put(-1500.0, 0.0), (-1440.0, 50.0));
        assert_eq!(put(0.0, 900.0), (-500.0, 750.0));
    }

    #[test]
    fn a_grown_photo_keeps_its_shape_and_fits_the_display() {
        let shape = Shape {
            photo: Size {
                width: 216.0,
                height: 114.0,
            },
            around: 12.0,
            rest: 125.0,
            least: 160.0,
        };
        let area = Rect::new(0.0, 0.0, 1536.0, 838.0);
        let size = |width| {
            let Size { width, height } = shape.size(width, area);
            (width, height)
        };
        assert_eq!(size(720.0), (720.0, 491.0));
        assert_eq!(size(10.0), (160.0, 211.0));
        assert!(size(9000.0).1 <= area.height);
    }
}
