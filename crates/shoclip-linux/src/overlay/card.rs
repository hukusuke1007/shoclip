//! 撮った後の知らせ。カニが、撮ったものの写真を差し出す。

use std::path::PathBuf;
use std::rc::Rc;

use gtk::cairo::ImageSurface;
use shoclip_core::geometry::{Point, Rect, Side, Size};

use super::crab::{self, CRAB};
use super::hud::{Film, Message, Mood, Part, Press, What};
use super::pen::{
    CHECK, CROSS, Color, FOLDER, GROW, Glyph, Kind, Pen, SHRINK, TRASH, Tone, Words, grown, middle,
};
use super::player::{Player, times};
use crate::sheet::surface;

const PHOTO: f64 = 216.0;
const TAG: f64 = 24.0;
/// 札の中の、左右の余白。
const SIDE: f64 = 10.0;
/// 写真の上に置く、閉じるボタンの大きさ。
const CLOSE: f64 = 28.0;
/// 閉じるボタンと、写真や札との間。
const NEAR: f64 = 4.0;
/// マウスを載せると、写真が浮く高さ。
const LIFT: f64 = 3.0;
/// 写真のまわりに見せる縁の幅。
const RIM: f64 = 6.0;
const AROUND: f64 = RIM * 2.0;
/// 縁の角の丸み。中の写真は、同じ中心で `RIM` だけ小さくする。
const ROUND: f64 = 17.0;
/// 写真を小さくするときの、幅の下限。カニと、左右のボタンが重ならない。
const LEAST: f64 = 160.0;
/// 写真がないときの、札の幅の上限。
const WIDEST: f64 = 340.0;
const BUTTON: f64 = 34.0;
/// 写真とボタンの間。
const APART: f64 = 11.0;
/// 札や進み具合の、写真の端からの間。
const INSET: f64 = RIM + 5.0;
/// カニが、写真の下の端に重なる高さ。
const HOLD: f64 = 40.0;
/// カニの真ん中から、右のボタンまで。
const ASIDE: f64 = 54.0;
/// 写真がないときの、札の下の端からカニの絵の上の端まで。
const UNDER: f64 = -2.0;
/// 再生のバーの高さと、つまみの大きさ。
const BAR: f64 = 34.0;
const KNOB: f64 = 10.0;
/// 写真を大きくしたときの幅。
pub(super) const BIG: f64 = 720.0;
/// 知らせの面の濃さ。
const SOLID: f64 = 0.95;
/// 写真の角から、縦と横の両方をつかめる長さと、辺から大きさを変えられる幅。
const CORNER: f64 = 18.0;
const EDGE: f64 = 8.0;

/// 再生に要るもの。
pub(super) struct Show {
    pub player: Rc<Player>,
    /// 「再生」「一時停止」「大きくする」「元の大きさに戻す」の名前
    names: [String; 4],
}

pub(super) struct Card {
    tone: Tone,
    pub photo: Option<ImageSurface>,
    pub files: Vec<PathBuf>,
    title: Option<Words>,
    mood: Mood,
    pub progress: Option<f64>,
    close: Option<String>,
    reveal: Option<String>,
    trash: Option<String>,
    is_saved: bool,
    button: Option<(Words, Press)>,
    pub show: Option<Show>,
    /// ハサミを外へ開いた角度
    pub angle: f64,
    /// 写真を運んでいる
    pub is_given: bool,
    /// 運んでいる写真が、戻せる範囲に入っている
    pub is_over: bool,
}

/// それぞれを置く所。
struct Places {
    photo: Option<Rect>,
    tag: Option<Rect>,
    crab: (f64, f64),
    close: Option<Rect>,
    reveal: Option<Rect>,
    trash: Option<Rect>,
    button: Option<Rect>,
    bar: Option<Bar>,
}

struct Bar {
    all: Rect,
    play: Rect,
    grow: Rect,
    slider: Rect,
    time: Rect,
}

/// 写真の高さ。細長い範囲でも、札とカニが重ならない高さを取る。
fn height(photo: Option<&ImageSurface>) -> f64 {
    let ratio = photo.map_or(0.625, |photo| {
        f64::from(photo.height()) / f64::from(photo.width().max(1))
    });
    ((PHOTO - AROUND) * ratio + AROUND)
        .round()
        .clamp(88.0, 162.0)
}

fn show(film: &Film<'_>, photo: Option<&ImageSurface>, file: PathBuf, scale: f64) -> Option<Show> {
    let photo = photo?;
    let wide = BIG * scale.clamp(1.0, 2.0);
    let tall = wide * f64::from(photo.height()) / f64::from(photo.width().max(1));
    #[allow(clippy::cast_possible_truncation)]
    let even = |side: f64| (side / 2.0).round() as i32 * 2;
    Some(Show {
        player: Player::new(file, film.seconds?, (even(wide), even(tall))),
        names: [film.play, film.pause, film.grow, film.shrink].map(str::to_owned),
    })
}

impl Card {
    pub fn new(message: &Message<'_>, scale: f64) -> Self {
        let photo = message.thumbnail.and_then(|image| surface(image).ok());
        let is_light = message.thumbnail.map_or_else(prefers_light, |image| {
            // 知らせは撮った範囲のそばに出るので、写真の明るさが、後ろのアプリにも合う。
            image.brightness() > 0.5
        });
        let has_photo = photo.is_some() || !message.files.is_empty();
        let widest = if has_photo {
            PHOTO - INSET * 2.0
        } else {
            WIDEST
        };
        let most = widest - left(message.mood) - SIDE;
        let title = |text: &str| Words::new(text, 13.0, Kind::Strong).within(most);
        let film = message.film.zip(message.files.first());
        Self {
            tone: if is_light { Tone::Light } else { Tone::Dark },
            files: message.files.to_vec(),
            title: message.title.map(title),
            mood: message.mood,
            progress: message.progress,
            close: message.close.map(str::to_owned),
            reveal: message.reveal.map(str::to_owned),
            trash: message.trash.map(str::to_owned),
            is_saved: message.is_saved,
            button: message
                .button
                .map(|(text, press)| (Words::new(text, 13.0, Kind::Strong), press)),
            show: film.and_then(|(film, file)| show(&film, photo.as_ref(), file.clone(), scale)),
            photo,
            angle: 0.0,
            is_given: false,
            is_over: false,
        }
    }

    fn has_photo(&self) -> bool {
        self.photo.is_some() || !self.files.is_empty()
    }

    fn long(&self) -> f64 {
        let title = self.title.as_ref();
        title.map_or(0.0, |title| left(self.mood) + title.size().width + SIDE)
    }

    /// 写真のほかの高さ。写真を大きくしても変わらない。
    pub fn rest(&self) -> f64 {
        let bar = if self.show.is_some() { BAR + 2.0 } else { 0.0 };
        CLOSE + NEAR + LIFT - HOLD + CRAB + bar
    }

    /// 元の大きさのときの、写真の大きさ。
    pub fn photo(&self) -> Size {
        Size {
            width: PHOTO,
            height: height(self.photo.as_ref()),
        }
    }

    /// 写真の幅の下限。
    pub fn least(&self) -> f64 {
        LEAST.max(self.long() + INSET * 2.0)
    }

    pub const fn around() -> f64 {
        AROUND
    }

    fn aside(&self) -> f64 {
        let button = self.button.as_ref();
        button.map_or(0.0, |(title, _)| title.size().width.ceil() + 24.0)
    }

    /// 元の大きさ。
    pub fn size(&self) -> Size {
        if self.has_photo() {
            let aside = self.aside();
            let wide = if aside > 0.0 {
                PHOTO.max(PHOTO / 2.0 + ASIDE + aside)
            } else {
                PHOTO
            };
            return Size {
                width: wide,
                height: self.photo().height + self.rest(),
            };
        }
        let beside = self.close.as_ref().map_or(0.0, |_| NEAR + TAG);
        Size {
            width: (self.long() + beside).max(CRAB),
            height: TAG + UNDER + CRAB,
        }
    }

    fn places(&self, size: Size) -> Places {
        if !self.has_photo() {
            let beside = self.close.as_ref().map_or(0.0, |_| NEAR + TAG);
            let (long, middle) = (self.long(), size.width / 2.0);
            let left = middle - (long + beside) / 2.0;
            return Places {
                photo: None,
                tag: self.title.as_ref().map(|_| Rect::new(left, 0.0, long, TAG)),
                crab: (middle - CRAB / 2.0, TAG + UNDER),
                close: self
                    .close
                    .as_ref()
                    .map(|_| Rect::new(left + long + NEAR, 0.0, TAG, TAG)),
                reveal: None,
                trash: None,
                button: None,
                bar: None,
            };
        }
        let wide = if self.show.is_some() {
            size.width
        } else {
            PHOTO
        };
        let photo = Rect::new(0.0, CLOSE + NEAR + LIFT, wide, size.height - self.rest());
        let below = photo.bottom() + APART;
        let round = |x: f64| Rect::new(x, below, BUTTON, BUTTON);
        Places {
            photo: Some(photo),
            tag: self
                .title
                .as_ref()
                .map(|_| Rect::new(INSET, photo.y + INSET, self.long(), TAG)),
            crab: (wide / 2.0 - CRAB / 2.0, photo.bottom() - HOLD),
            close: self
                .close
                .as_ref()
                .map(|_| Rect::new(wide - CLOSE, 0.0, CLOSE, CLOSE)),
            reveal: self.reveal.as_ref().map(|_| round(0.0)),
            trash: self.trash.as_ref().map(|_| round(wide - BUTTON)),
            button: self
                .button
                .as_ref()
                .map(|_| Rect::new(wide / 2.0 + ASIDE, below, self.aside(), BUTTON)),
            bar: self
                .show
                .as_ref()
                .map(|show| bar(show, Rect::new(0.0, size.height - BAR, wide, BAR))),
        }
    }

    /// 押せる所。重なる所では、先のものが受け取る。
    pub fn parts(&self, size: Size) -> Vec<Part> {
        let places = self.places(size);
        let mut parts = Vec::new();
        let mut add = |place: Option<Rect>, press: Press, tip: Option<&String>| {
            let tip = tip.map_or("", |tip| tip.as_str());
            parts.extend(place.map(|place| Part::new(place, What::Tell(press), tip)));
        };
        add(places.close, Press::Close, self.close.as_ref());
        add(places.reveal, Press::Reveal, self.reveal.as_ref());
        add(places.trash, Press::Trash, self.trash.as_ref());
        if let Some((_, press)) = &self.button {
            add(places.button, *press, None);
        }
        if let (Some(bar), Some(show)) = (&places.bar, &self.show) {
            let play = usize::from(show.player.is_playing.get());
            let grow = 2 + usize::from(self.is_big(size));
            add(Some(bar.play), Press::Play, Some(&show.names[play]));
            add(Some(bar.grow), Press::Grow, Some(&show.names[grow]));
            parts.push(Part::new(bar.slider, What::Slider, ""));
            parts.push(Part::new(bar.all, What::Body, ""));
        }
        let (x, y) = places.crab;
        // カニに重なっていても、写真をつかめるようにする。
        if let Some(photo) = places.photo {
            let what = if self.files.is_empty() {
                What::Body
            } else {
                What::Photo
            };
            parts.push(Part::new(photo, what, ""));
        }
        parts.push(Part::new(crab::body(x, y), What::Body, ""));
        parts.extend(places.tag.map(|tag| Part::new(tag, What::Body, "")));
        parts
    }

    /// 元より大きいか。
    pub fn is_big(&self, size: Size) -> bool {
        size.width > PHOTO + 1.0
    }

    /// `at` にある、写真の辺か角。大きさを変えられなければ `None`。
    pub fn side(&self, size: Size, at: Point) -> Option<Side> {
        self.show.as_ref()?;
        let places = self.places(size);
        let area = places.photo?;
        // 下の辺の真ん中には、写真を差し出しているハサミがある。
        let claws = crab::body(places.crab.0, places.crab.1);
        if (claws.x..claws.right()).contains(&at.x) && at.y > claws.y {
            return None;
        }
        let corner = Side::at(area, at, CORNER);
        if corner.is_corner() {
            return Some(corner);
        }
        let edge = Side::at(area, at, EDGE);
        (edge.x != 0 || edge.y != 0).then_some(edge)
    }

    /// 再生の位置。0 から 1。
    pub fn slide(&self, size: Size, x: f64) -> f64 {
        let bar = self.places(size).bar;
        bar.map_or(0.0, |bar| {
            let long = bar.slider.width - KNOB;
            ((x - bar.slider.x - KNOB / 2.0) / long).clamp(0.0, 1.0)
        })
    }

    pub fn paint(&self, pen: &Pen<'_>, size: Size, hover: Option<What>) {
        let places = self.places(size);
        let tone = self.tone;
        if self.is_over {
            ring(pen, size);
        }
        if let Some(photo) = places.photo.filter(|_| !self.is_given) {
            let lifts = hover == Some(What::Photo);
            let y = if lifts { photo.y - LIFT } else { photo.y };
            self.paint_photo(pen, Rect { y, ..photo });
        } else if let Some(tag) = places.tag {
            self.paint_tag(pen, tag);
        }
        let button = |place: Option<Rect>, press: Press, paint: &dyn Fn(Rect)| {
            if let Some(place) = place {
                let by = place.height / 2.0;
                pen.plate(place, by, tone, SOLID);
                if hover == Some(What::Tell(press)) {
                    pen.fill(place, by, tone.ink(), 0.14);
                }
                paint(place);
            }
        };
        let mark =
            |glyph: Glyph, side: f64| move |place: Rect| pen.glyph(glyph, side, place, tone.ink());
        // 保存できているものなら、残して閉じることが分かるように、チェックにする。
        let close = if self.is_saved { CHECK } else { CROSS };
        button(places.close, Press::Close, &mark(close, 15.0));
        button(places.reveal, Press::Reveal, &mark(FOLDER, 16.0));
        button(places.trash, Press::Trash, &mark(TRASH, 16.0));
        if let Some((title, press)) = &self.button {
            button(places.button, *press, &|place| {
                let size = title.size();
                let (x, y) = middle(place, size.width, size.height);
                pen.write(title, Point { x, y }, tone.ink());
            });
        }
        if let (Some(bar), Some(show)) = (&places.bar, &self.show) {
            self.paint_bar(pen, bar, show, (size, hover));
        }
        crab::draw(pen, places.crab, self.angle, self.mood == Mood::Sad);
    }

    fn paint_photo(&self, pen: &Pen<'_>, place: Rect) {
        let tone = self.tone;
        pen.plate(place, ROUND, tone, SOLID);
        let inner = grown(place, -RIM);
        pen.round(inner, ROUND - RIM);
        pen.inside(|| {
            pen.fill(inner, 0.0, tone.paper(), 1.0);
            let show = self.show.as_ref();
            let shown = show.map(|show| show.player.shown.borrow());
            let picture = shown.as_ref().and_then(|shown| shown.as_ref());
            // 札と進み具合が、絵に紛れないようにする。
            let alpha = if self.mood == Mood::Busy { 0.55 } else { 1.0 };
            if let Some(picture) = picture.or(self.photo.as_ref()) {
                pen.picture(picture, inner, alpha);
            }
        });
        if let Some(show) = &self.show
            && !show.player.is_playing.get()
            && show.player.at.get() == 0.0
        {
            // 押すと再生できることの印。カニのハサミを避けて、少し上に置く。
            const MARK: f64 = 36.0;
            let above = Rect {
                height: place.height - 32.0,
                ..place
            };
            let (x, y) = middle(above, MARK, MARK);
            pen.plate(Rect::new(x, y, MARK, MARK), MARK / 2.0, tone, 0.82);
            play(pen, Rect::new(x, y, MARK, MARK), tone.ink());
        }
        if let Some(progress) = self.progress {
            let long = place.width - INSET * 2.0;
            let line = |long: f64| {
                let y = place.y + INSET + TAG + 8.0;
                Rect::new(place.x + INSET, y, long, 4.0)
            };
            pen.fill(line(long), 2.0, tone.ink(), 0.28);
            let done = long * progress.clamp(0.0, 1.0);
            if done > 0.0 {
                pen.fill(line(done), 2.0, tone.ink(), 1.0);
            }
        }
        if self.title.is_some() {
            let (x, y) = (place.x + INSET, place.y + INSET);
            self.paint_tag(pen, Rect::new(x, y, self.long(), TAG));
        }
    }

    /// 撮れなかったことなどを伝える札。写真があれば、その左上に載せる。
    fn paint_tag(&self, pen: &Pen<'_>, place: Rect) {
        let Some(title) = &self.title else { return };
        let (tone, by) = (self.tone, TAG / 2.0);
        let ink = if self.mood == Mood::Sad {
            pen.fill(place, by, Color::BAD, 1.0);
            Color::WHITE
        } else {
            pen.plate(place, by, tone, SOLID);
            tone.ink()
        };
        if self.mood == Mood::Done {
            let check = Rect::new(place.x + 9.0, place.y + 5.0, 14.0, 14.0);
            pen.glyph(CHECK, 14.0, check, ink);
        }
        let x = place.x + left(self.mood);
        let (_, y) = middle(place, 0.0, title.size().height);
        pen.write(title, Point { x, y }, ink);
    }

    fn paint_bar(
        &self,
        pen: &Pen<'_>,
        bar: &Bar,
        show: &Show,
        (size, hover): (Size, Option<What>),
    ) {
        let (tone, ink) = (self.tone, self.tone.ink());
        pen.plate(bar.all, BAR / 2.0, tone, SOLID);
        for (place, press) in [(bar.play, Press::Play), (bar.grow, Press::Grow)] {
            if hover == Some(What::Tell(press)) {
                pen.fill(place, place.height / 2.0, ink, 0.14);
            }
        }
        let player = &show.player;
        if player.is_playing.get() {
            let (x, y) = middle(bar.play, 9.0, 11.0);
            for x in [x, x + 5.5] {
                pen.fill(Rect::new(x, y, 3.5, 11.0), 1.0, ink, 1.0);
            }
        } else {
            play(pen, bar.play, ink);
        }
        let glyph = if self.is_big(size) { SHRINK } else { GROW };
        pen.glyph(glyph, 14.0, bar.grow, ink);
        let time = Words::new(&times(player.at.get(), player.seconds), 11.0, Kind::Small);
        let words = time.size();
        let (_, y) = middle(bar.time, 0.0, words.height);
        let x = bar.time.right() - words.width;
        pen.write(&time, Point { x, y }, ink);

        let long = bar.slider.width - KNOB;
        let done = long * (player.at.get() / player.seconds).clamp(0.0, 1.0);
        let (left, middle) = (bar.slider.x + KNOB / 2.0, BAR.mul_add(0.5, bar.all.y));
        let line = |long: f64| Rect::new(left, middle - 2.0, long, 4.0);
        pen.fill(line(long), 2.0, ink, 0.28);
        if done > 0.0 {
            pen.fill(line(done), 2.0, ink, 1.0);
        }
        let at = Point {
            x: left + done,
            y: middle,
        };
        pen.dot(at, KNOB / 2.0, ink);
    }
}

fn prefers_light() -> bool {
    use gtk::prelude::*;
    let name = gtk::Settings::default().and_then(|settings| settings.gtk_theme_name());
    name.is_none_or(|name| !name.to_lowercase().contains("dark"))
}

/// 札の文字の左の余白。撮れたときは、印を置く。
fn left(mood: Mood) -> f64 {
    if mood == Mood::Done { 26.0 } else { SIDE }
}

fn bar(show: &Show, all: Rect) -> Bar {
    let side = BAR - 8.0;
    let round = |x: f64| Rect::new(x, all.y + 4.0, side, side);
    let (play, grow) = (round(all.x + 4.0), round(all.right() - 4.0 - side));
    let seconds = show.player.seconds;
    let wide = Words::new(&times(seconds, seconds), 11.0, Kind::Small)
        .size()
        .width;
    let time = Rect::new(grow.x - 4.0 - wide, all.y, wide, BAR);
    let left = play.right() + 3.0;
    Bar {
        all,
        play,
        grow,
        slider: Rect::new(left, all.y, time.x - 5.0 - left, BAR),
        time,
    }
}

/// 再生の三角。
fn play(pen: &Pen<'_>, place: Rect, color: Color) {
    let (x, y) = middle(place, 9.0, 12.0);
    // 三角形は、真ん中に置くと左に寄って見える。
    let x = x + 1.0;
    pen.shape(&[(x, y), (x + 10.0, y + 6.0), (x, y + 12.0)], color);
}

/// 運んでいる写真を、戻せる範囲。どの背景でも見えるように、中は灰色、線は白に暗い縁を付ける。
fn ring(pen: &Pen<'_>, size: Size) {
    let area = Rect::new(0.0, 0.0, size.width, size.height);
    pen.fill(area, 26.0, Color::RIM, 0.16);
    pen.edge(area, 26.0, (Color::DARK, 1.0), 4.0);
    pen.edge(grown(area, -1.0), 25.0, (Color::WHITE, 1.0), 2.0);
}
