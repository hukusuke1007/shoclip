//! 録画の進行。状態の遷移は `shoclip_core::session` が決め、ここは、決まったことを行う。
//!
//! 画面の部品はメインスレッドでしか使えないので、起きたことはすべて [`post`] で集め、順に処理する。

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

use shoclip_core::clock::{clock, room};
use shoclip_core::geometry::{Rect, frame, still};
use shoclip_core::limits::SPARE_BYTES;
use shoclip_core::motion::{FRAMES, Motion};
use shoclip_core::name;
use shoclip_core::session::{Action, Event, Id, Kind, Phase, Session};
use shoclip_core::settings::Format;
use shoclip_core::trouble::Trouble;
use shoclip_service::{Service, System};
use tauri::AppHandle;

use crate::agent::{self, Owner, Take, Taken, Wish};
use crate::leave;
use crate::notice::{Cut, Note, Notice};
use crate::os::capture::{self, Shot};
use crate::os::overlay::{Choice, Content, Frame, Hud, Place, Press, Screen, Selection, Spot};
use crate::os::sound::Sound;
use crate::os::thumbnail::Thumbnail;
use crate::os::{self, MainThreadMarker, desktop, disk, keys, permission, typing};
use crate::stage::{Reel, Stage};
use crate::store::{self, Clip, Job, Moved, Stored, Unsaved};
use crate::system::{self, Desktop};
use crate::tray::{self, Face};
use crate::windows;

/// 起きたこと。
pub enum Signal {
    Session(Event),
    Chosen(Choice),
    Ended(Id, Result<capture::Take, Trouble>),
    /// 画像を撮れなかった
    NotShot(Id, Trouble),
    Progress(Id, f64),
    Stored(Id, Stored),
    /// 別の保存先を選んだ。取り消したら `None`
    Picked(Option<PathBuf>),
    Moved(Moved),
    /// 前回のものがあるかを見た
    Looked {
        is_there: bool,
    },
    /// ゴミ箱に入れた、または入れられなかった
    Trashed(Id, bool),
    /// Finder で見せる
    Reveal(PathBuf),
    Tick(Id),
    /// 処理中のカニを、次の形にする
    Move,
    Expired(Id, u64),
    /// 停止ボタンや知らせの部品が押された
    Press(Id, Press),
    /// 最後に出した停止ボタンか知らせを押す
    #[cfg(feature = "drive")]
    PressLast(Press),
    /// 録画を、すべて止める
    StopAll,
    /// メニューバーのアイコンが押された
    Clicked,
    /// 知らせを出している間に、Esc が押された
    Escape,
    /// 知らせを出している間に、ゴミ箱に入れるショートカットが押された
    TrashKey,
    /// 動画の知らせにマウスを載せている間に、スペースが押された、または離された
    Space(bool),
    /// 受け取っているキーを、受け取り続けるかを見直す
    Watch,
    /// ショートカットを登録し直した。`waits` は、設定の窓で新しいキーを待っているか
    #[cfg_attr(
        target_os = "linux",
        expect(dead_code, reason = "キーは、デスクトップの設定で変える")
    )]
    Keys {
        waits: bool,
    },
    SaveElsewhere,
    RevealLast,
    /// メニューバーのアイコンにマウスが載った
    Pointed,
    Refresh,
    Show(fn(&AppHandle)),
    /// 撮っているものがなくなったら、開き直す
    Restart,
    /// 画像を撮り始めた、または撮り終えた
    Shoots(bool),
    AgentRecords(Wish),
    /// 頼まれた録画の結果を聞かれた。長さを頼まれていれば、`now` でない限り、そこまで撮る
    AgentStops {
        door: u64,
        owner: Owner,
        now: bool,
        done: Sender<Taken>,
    },
    /// 録画を頼んだ相手がいなくなった。`None` なら、受付をやめたので全員
    AgentLeaves(Option<Owner>),
    /// 頼まれた録画を、置き終えた
    AgentStored(Id, Taken),
    Quit,
    /// 終了を頼まれてから、待つ限りの時間がたった
    GiveUp,
}

/// 終了を頼まれてから、保存を待つ長さ。保存先が応答しないと、いつまでも終われない。
const LEAVE_LIMIT: Duration = Duration::from_secs(60);

thread_local! {
    static CONTROL: RefCell<Option<Control>> = const { RefCell::new(None) };
}
/// メニューを作るときに読む。
static HAS_UNSAVED: AtomicBool = AtomicBool::new(false);

pub fn start(app: &AppHandle, service: Arc<Service>) {
    let control = Control {
        app: app.clone(),
        service,
        session: Session::default(),
        selection: None,
        stages: BTreeMap::new(),
        notices: 0,
        face: Face::Rest,
        is_carrying: false,
        caught: Caught::default(),
        space: Space::default(),
        droppable: None,
        is_watched: false,
        touched: None,
        is_unused: false,
        waits_keys: false,
        unsaved: Vec::new(),
        shooting: 0,
        motion: None,
        moves_at: None,
        is_picking: false,
        is_moving: false,
        has_last: false,
        quits: None,
        restarts: false,
        takes: BTreeMap::new(),
    };
    CONTROL.set(Some(control));
    post(Signal::Pointed);
}

/// いつも後で処理する。画面の部品を片付けている途中で、別のことを始めない。
pub fn post(signal: Signal) {
    os::post(move || run(signal));
}

fn post_after(wait: Duration, signal: Signal) {
    os::after(wait, move || run(signal));
}

fn run(signal: Signal) {
    if let Some(mtm) = MainThreadMarker::new() {
        CONTROL.with_borrow_mut(|control| {
            if let Some(control) = control {
                control.on(signal, mtm);
            }
        });
    }
}

pub fn has_unsaved() -> bool {
    HAS_UNSAVED.load(Ordering::Relaxed)
}

/// 知らせを出している間だけ、ほかのアプリより先に受け取るキー。
#[derive(Default, PartialEq, Eq)]
struct Caught {
    escape: bool,
    /// ゴミ箱に入れるショートカット
    trash: Option<String>,
    /// 再生と一時停止
    space: bool,
}

/// ほかのアプリより先に受け取るキーを、受け取り続けるかを見直す間隔。
const WATCH: Duration = Duration::from_millis(200);

/// 知らせを出してから、ほかのアプリを使い始めても、Esc などを知らせのものにする長さ。
const FRESH: Duration = Duration::from_secs(10);

/// スペースの押され方。
#[derive(Default)]
struct Space {
    is_down: bool,
    /// 最後に離した時刻
    freed: Option<Instant>,
}

struct Control {
    app: AppHandle,
    service: Arc<Service>,
    session: Session,
    selection: Option<Selection>,
    /// 撮影ごとの、画面に出しているもの。撮影でない知らせにも、番号を付けて入れる
    stages: BTreeMap<Id, Stage>,
    /// 知らせに付けた番号の、最後のもの
    notices: u64,
    /// メニューバーの、今の形
    face: Face,
    /// 知らせの写真を運んでいる
    is_carrying: bool,
    /// 知らせのために受け取っているキー
    caught: Caught,
    space: Space,
    /// Esc で中断する録画
    droppable: Option<Id>,
    /// 受け取っているキーを見直すことが、もう決まっているか
    is_watched: bool,
    /// 利用者が知らせに最後に触れた時刻。知らせを出したときも含む
    touched: Option<Instant>,
    /// `touched` の後、まだほかのアプリを使っていないか。Esc 自身もキーなので、押される前に見ておく
    is_unused: bool,
    /// 設定の窓で、新しいキーを待っている
    waits_keys: bool,
    unsaved: Vec<Unsaved>,
    /// 撮っている途中の画像の数
    shooting: u32,
    /// 処理中のカニの動き
    motion: Option<Motion>,
    /// 別の保存先へ移した結果を出す場所
    moves_at: Option<Stage>,
    /// 別の保存先を選んでもらっている
    is_picking: bool,
    /// 別の保存先へ写している
    is_moving: bool,
    /// メニューに「前回の動画」を出しているか
    has_last: bool,
    /// 保存が終わったら終了する。頼まれた時刻
    quits: Option<Instant>,
    /// 撮っているものがなくなったら、開き直す
    restarts: bool,
    /// エージェントとコマンドが頼んだ録画。撮っているのは1つずつ
    takes: BTreeMap<Id, Take>,
}

impl Control {
    fn on(&mut self, signal: Signal, mtm: MainThreadMarker) {
        match signal {
            Signal::Session(event) => self.step(event, mtm),
            Signal::Chosen(Choice::Cancel) => self.step(Event::Cancel, mtm),
            Signal::Chosen(Choice::Region(screen, region)) => {
                self.selection = None;
                match self.session.on(Event::Selected) {
                    Some(Action::Start(id)) => self.record(id, screen, region, mtm),
                    Some(Action::Shoot(id)) => self.shoot(id, screen, region),
                    _ => {}
                }
            }
            Signal::Ended(id, Ok(take)) => {
                if let Some(reel) = self.reel(id) {
                    reel.job.take = take;
                }
                self.step(Event::Ended(id), mtm);
            }
            Signal::Ended(id, Err(reason)) => {
                if self.session.is_taking(id) {
                    self.failed(id, &reason, mtm);
                }
            }
            Signal::NotShot(id, reason) => self.failed(id, &reason, mtm),
            Signal::Progress(id, value) => {
                if let Some(hud) = self.hud(id) {
                    hud.set_progress(value);
                }
            }
            Signal::Stored(id, stored) => self.stored(id, stored, mtm),
            Signal::Moved(moved) => self.moved(moved, mtm),
            Signal::Picked(folder) => self.picked(folder),
            Signal::Looked { is_there } => {
                if self.has_last != is_there {
                    self.refresh();
                }
            }
            Signal::Trashed(id, is_done) => self.trashed(id, is_done, mtm),
            Signal::Reveal(file) => desktop::reveal(&file),
            Signal::Tick(id) => self.tick(id, mtm),
            Signal::Move => self.animate(),
            Signal::Expired(id, notice) => self.expired(id, notice),
            Signal::Press(id, press) => self.press(id, press, mtm),
            #[cfg(feature = "drive")]
            Signal::PressLast(press) => {
                let stops = matches!(
                    press,
                    Press::Stop | Press::Grab | Press::Carry(_) | Press::Stretch(..)
                );
                let has = |stage: &Stage| stage.hud.is_some() && stage.reel.is_some() == stops;
                let last = self.stages.iter().rfind(|(_, stage)| has(stage));
                if let Some(id) = last.map(|(id, _)| *id) {
                    self.press(id, press, mtm);
                }
            }
            Signal::StopAll => self.stop_all(mtm),
            // 2つ以上なら、メニューが開く。
            Signal::Clicked => {
                if self.face == Face::One {
                    self.stop_all(mtm);
                }
            }
            Signal::Escape => self.escape(mtm),
            Signal::TrashKey => self.trash_key(mtm),
            Signal::Space(is_down) => self.space(is_down, mtm),
            Signal::Watch => self.is_watched = false,
            Signal::Keys { waits } => {
                self.waits_keys = waits;
                // 登録し直したときに、外れている。
                self.catch(Caught::default());
            }
            Signal::SaveElsewhere => self.save_elsewhere(None, mtm),
            Signal::RevealLast => self.look(|file| Some(Signal::Reveal(file))),
            Signal::Pointed => self.look(|_| None),
            Signal::Refresh => self.refresh(),
            Signal::Show(show) => show(&self.app),
            Signal::Restart => self.restarts = true,
            Signal::Shoots(true) => self.shooting += 1,
            Signal::Shoots(false) => self.shooting -= 1,
            Signal::AgentRecords(wish) => self.agent_records(wish, mtm),
            Signal::AgentStops {
                door,
                owner,
                now,
                done,
            } => self.agent_stops((door, owner), now, done, mtm),
            Signal::AgentLeaves(owner) => self.agent_leaves(owner, mtm),
            Signal::AgentStored(id, taken) => self.agent_stored(id, taken, mtm),
            Signal::Quit => self.quit(mtm),
            Signal::GiveUp => self.give_up(mtm),
        }
        self.settle();
    }

    /// 起きたことを処理した後に、メニューバー、Esc、終了の扱いを、今の様子に合わせる。
    fn settle(&mut self) {
        leave::set_busy(self.is_busy());
        if self.restarts && !self.session.is_selecting() && !self.is_busy() {
            self.app.request_restart();
        }
        let face = Face::of(
            self.stages
                .values()
                .filter(|one| one.reel.is_some())
                .count(),
        );
        if self.face != face {
            self.face = face;
            tray::set_face(&self.app, face);
            self.show_time();
        }
        // 範囲を選んでいる間の Esc は選択画面が、運んでいる間は macOS が使う。
        let is_free = !self.session.is_selecting() && !self.is_carrying && !self.waits_keys;
        self.droppable = self.escaped_reel().filter(|_| is_free);
        self.is_unused = self.touched.is_some_and(keys::is_unused_since);
        let is_on = |can: fn(&Stage) -> bool| is_free && self.is_pointed(can);
        let has = |can: fn(&Stage) -> bool| {
            let mut stages = self.stages.values().filter(|stage| can(stage));
            is_on(can) || keys::CATCHES && is_free && stages.any(|stage| self.is_first(stage))
        };
        self.catch(Caught {
            escape: self.droppable.is_some() || has(|stage| stage.can_escape),
            trash: has(|stage| stage.can_trash)
                .then(|| tray::accelerator(&self.service.settings().trash_shortcut)),
            space: is_on(|stage| stage.can_play),
        });
        if !self.caught.space {
            self.space.is_down = false;
        }
        if self.caught != Caught::default() && !self.is_watched {
            self.is_watched = true;
            post_after(WATCH, Signal::Watch);
        }
        let (works, now) = (self.is_working(), Instant::now());
        if let Some(motion) = &mut self.motion {
            motion.set(works, now);
        } else if works && !os::reduces_motion() {
            self.motion = Some(Motion::start(now));
            post_after(Motion::wait(), Signal::Move);
        }
        #[cfg(target_os = "linux")]
        self.step_aside();
    }

    /// 画像を撮る間だけ、自分の窓を隠す。macOS では、撮るときに除ける。
    #[cfg(target_os = "linux")]
    fn step_aside(&self) {
        let is_aside = self.shooting > 0;
        for stage in self.stages.values() {
            for hud in stage.huds() {
                hud.step_aside(is_aside);
            }
            if let Some(reel) = &stage.reel {
                reel.frame.step_aside(is_aside);
            }
        }
    }

    /// 知らせのために受け取るキーを、`next` だけにする。
    fn catch(&mut self, next: Caught) {
        const ESCAPE: &str = "Escape";
        const SPACE: &str = "Space";
        if self.caught == next {
            return;
        }
        if next.escape {
            keys::catch(&self.app, ESCAPE, |is_down| {
                is_down.then_some(Signal::Escape)
            });
        } else {
            keys::release(&self.app, ESCAPE);
        }
        if next.space {
            keys::catch(&self.app, SPACE, |is_down| Some(Signal::Space(is_down)));
        } else {
            keys::release(&self.app, SPACE);
        }
        if let Some(old) = self
            .caught
            .trash
            .as_ref()
            .filter(|_| self.caught.trash != next.trash)
        {
            keys::release(&self.app, old);
        }
        if let Some(key) = &next.trash {
            keys::catch(&self.app, key, |is_down| {
                is_down.then_some(Signal::TrashKey)
            });
        }
        self.caught = next;
    }

    fn hud(&self, id: Id) -> Option<&Hud> {
        self.stages.get(&id)?.hud.as_ref()
    }

    /// 撮ったものを処理しているか。録画中は、赤いカニで示すので含めない。
    fn is_working(&self) -> bool {
        self.is_moving || self.shooting > 0 || self.session.is_storing()
    }

    /// 動き出すのはいつも、次の形の知らせを1つだけ出しているとき。
    fn animate(&mut self) {
        let Some(motion) = self.motion else { return };
        let frame = motion.frame(Instant::now());
        // 録画中は、赤いカニのままにする。
        let hides = self.face != Face::Rest;
        match frame {
            Some(frame) => {
                if !hides {
                    tray::show_moving(&self.app, frame);
                }
                for hud in self.stages.values().filter_map(|stage| stage.hud.as_ref()) {
                    #[allow(clippy::cast_precision_loss)]
                    hud.nip(frame as f64 / f64::from(FRAMES));
                }
            }
            None => {
                self.motion = None;
                if !hides {
                    tray::stop_moving(&self.app);
                }
                return;
            }
        }
        post_after(Motion::wait(), Signal::Move);
    }

    /// 今終わると、撮ったものを失うか。
    fn is_busy(&self) -> bool {
        self.is_moving || !self.session.is_idle()
    }

    fn step(&mut self, event: Event, mtm: MainThreadMarker) {
        if matches!(event, Event::Shortcut(_)) {
            // 保存が終わるのを待って、終わるところ。
            if self.quits.is_some() {
                return;
            }
            // 許可がないと、選んでも撮れない。先に許可を頼む。
            if !self.session.is_selecting() && !permission::is_allowed() {
                windows::show_permission(&self.app);
                return;
            }
        }
        match self.session.on(event) {
            Some(Action::ShowSelection(kind)) => {
                self.selection = None;
                let texts = &self.service.texts().screen;
                let hint = match kind {
                    Kind::Video => &texts.record,
                    Kind::Image => &texts.shoot,
                };
                let choose = |choice| post(Signal::Chosen(choice));
                self.selection = Some(Selection::show(&[hint, &texts.cancel], choose, mtm));
            }
            Some(Action::HideSelection) => self.selection = None,
            Some(Action::ShowTime(id)) => {
                if let Some(reel) = self.reel(id) {
                    reel.began = Some(Instant::now());
                }
                if let Some(take) = self.takes.get_mut(&id) {
                    take.begin(id);
                } else if self.service.settings().plays_video_sound {
                    system::play(Sound::Start);
                }
                self.tick(id, mtm);
            }
            Some(Action::Stop(id)) => {
                if let Some(reel) = self.reel(id) {
                    reel.recording.stop();
                }
            }
            Some(Action::Store(id)) => self.store(id, mtm),
            // 撮り始めるのは、範囲が分かっている所で行う。
            Some(Action::Start(_) | Action::Shoot(_)) | None => {}
        }
    }

    fn reel(&mut self, id: Id) -> Option<&mut Reel> {
        self.stages.get_mut(&id)?.reel.as_mut()
    }

    fn stop_all(&mut self, mtm: MainThreadMarker) {
        let going = self.stages.iter().filter(|(_, stage)| stage.reel.is_some());
        for id in going.map(|(id, _)| *id).collect::<Vec<_>>() {
            self.step(Event::Stop(id), mtm);
        }
    }

    fn record(&mut self, id: Id, screen: Screen, region: Rect, mtm: MainThreadMarker) {
        self.stages.insert(id, Stage::at(Some((screen, region))));
        let settings = self.service.settings();
        let is_agent = self.is_for_agent(id);
        let format = if is_agent {
            Format::Mp4
        } else {
            settings.format
        };
        let shot = Shot {
            display: screen.display,
            frame: frame(region, screen.scale),
            scale: screen.scale,
            rate: if is_agent {
                settings.mp4_rate
            } else {
                settings.rate()
            },
            file: self.service.files().recording(id, "mp4"),
        };
        if is_full(&shot) {
            return self.failed(id, &Trouble::Full, mtm);
        }
        let job = Job {
            shot: shot.clone(),
            format,
            stem: name::stem(jiff::ZonedDateTime::now().datetime()),
            take: capture::Take::default(),
        };
        // 録画から外すアプリとして見つかるように、撮り始める前に出す。
        let press: Rc<dyn Fn(Press)> = Rc::new(press(id));
        let frame = Frame::show(&screen, region, &press, mtm);
        let hud = self.show_bar(id, (&screen, region), None, &clock(0), mtm);
        let cancel = self.show_cancel(id, (&screen, region), &hud, mtm);
        // エージェントの録画の長さは、頼まれたときに決まっている。
        let longest = self.takes.get(&id).map_or_else(
            || {
                let minutes = settings.minutes()?;
                Some(Duration::from_secs(u64::from(minutes) * 60))
            },
            |take| Some(take.limit),
        );
        let recording = capture::start(shot, move |notice| match notice {
            capture::Notice::Started => post(Signal::Session(Event::Started(id))),
            capture::Notice::Ended(result) => post(Signal::Ended(id, result)),
        });
        if let Some(stage) = self.stages.get_mut(&id) {
            stage.hud = Some(hud);
            stage.cancel = Some(cancel);
            stage.reel = Some(Reel {
                job,
                frame,
                recording,
                began: None,
                // エージェントに頼んだ後の Esc は、使っているアプリのもの。
                held: (!is_agent).then(Instant::now),
                longest,
                room: room(&clock(0)).len(),
            });
        }
    }

    /// 時間と停止ボタンを出す。
    fn show_bar(
        &self,
        id: Id,
        (screen, region): (&Screen, Rect),
        spot: Option<Spot>,
        time: &str,
        mtm: MainThreadMarker,
    ) -> Hud {
        let words = &self.service.texts().screen;
        let content = Content::Recording {
            time,
            stop: &words.stop,
            carry: &words.carry,
        };
        let (at, press) = (Place::Beside(spot), Rc::new(press(id)));
        Hud::show(screen, region, at, &self.others(id), &content, press, mtm)
    }

    /// 録画を中断するボタンを、停止ボタン `bar` と同じ高さに出す。
    fn show_cancel(
        &self,
        id: Id,
        (screen, region): (&Screen, Rect),
        bar: &Hud,
        mtm: MainThreadMarker,
    ) -> Hud {
        let words = &self.service.texts().screen;
        let content = Content::Cancel {
            title: &words.cancel_button,
            tip: &format!("{} esc", words.cancel_recording),
        };
        let mut others = self.others(id);
        others.push(bar);
        let (at, press) = (Place::Opposite(bar), Rc::new(press(id)));
        Hud::show(screen, region, at, &others, &content, press, mtm)
    }

    /// 時間の字数が増えて入らなくなったら、同じ所に、広げて出し直す。
    fn widen_bar(&mut self, id: Id, time: &str, mtm: MainThreadMarker) {
        let Some(stage) = self.stages.get(&id) else {
            return;
        };
        let (Some((screen, region)), Some(hud)) = (stage.place, &stage.hud) else {
            return;
        };
        let (spot, chosen) = (hud.spot(), hud.chosen_spot());
        let hud = self.show_bar(id, (&screen, region), spot, time, mtm);
        if let Some(stage) = self.stages.get_mut(&id) {
            if let Some(cancel) = &stage.cancel
                && let Some(from) = cancel.spot()
            {
                cancel.follow(&screen, region, &hud, from, 0.0);
            }
            stage.hud = Some(hud);
            stage.spot = chosen.or(stage.spot);
            if let Some(reel) = &mut stage.reel {
                reel.room = time.len();
            }
        }
    }

    /// `id` のほかに、今出ているもの。
    fn others(&self, id: Id) -> Vec<&Hud> {
        let others = self.stages.iter().filter(|(of, _)| **of != id);
        others.flat_map(|(_, stage)| stage.huds()).collect()
    }

    fn shoot(&mut self, id: Id, screen: Screen, region: Rect) {
        self.stages.insert(id, Stage::at(Some((screen, region))));
        self.shooting += 1;
        let service = self.service.clone();
        thread::spawn(move || {
            thread::sleep(os::SETTLE);
            let frame = still(region, screen.scale);
            let stem = name::stem(jiff::ZonedDateTime::now().datetime());
            let shot = store::shoot(&service, screen.display, frame, stem, id);
            post(Signal::Shoots(false));
            post(match shot {
                Ok(stored) => Signal::Stored(id, stored),
                Err(reason) => Signal::NotShot(id, reason),
            });
        });
    }

    /// 経過時間を進める。上限に届いたら止める。
    fn tick(&mut self, id: Id, mtm: MainThreadMarker) {
        if self.session.phase(id) != Some(Phase::Recording) {
            return;
        }
        let Some(stage) = self.stages.get_mut(&id) else {
            return;
        };
        let Some((reel, began)) = stage
            .reel
            .as_ref()
            .and_then(|reel| Some((reel, reel.began?)))
        else {
            return;
        };
        let time = reel.time();
        if let Some(hud) = &stage.hud {
            hud.set_time(&time);
        }
        let elapsed = began.elapsed();
        // つかんでいる間は、出し直さない。
        let is_tight = time.len() > reel.room && stage.grabbed.is_none();
        stage.cut = match reel.longest.filter(|longest| elapsed >= *longest) {
            Some(longest) => {
                let minutes = longest.as_secs() / 60;
                Some(Cut::Longest { minutes })
            }
            None => is_full(&reel.job.shot).then_some(Cut::Full),
        };
        if stage.cut.is_some() {
            self.step(Event::Stop(id), mtm);
            return;
        }
        if is_tight {
            self.widen_bar(id, &time, mtm);
        }
        self.show_time();
        let next = Duration::from_secs(elapsed.as_secs() + 1);
        post_after(next.saturating_sub(elapsed), Signal::Tick(id));
    }

    /// メニューバーには、いちばん先に始めた録画の経過時間を出す。
    fn show_time(&self) {
        if let Some(reel) = self.stages.values().find_map(|stage| stage.reel.as_ref()) {
            tray::show_time(&self.app, &reel.time());
        }
    }

    /// 枠と停止ボタンを片付ける。
    fn finish(&mut self, id: Id) -> Option<Job> {
        let stage = self.stages.get_mut(&id)?;
        stage.clear();
        stage.reel.take().map(|reel| reel.job)
    }

    /// 録画を中断する。
    fn drop_reel(&mut self, id: Id, mtm: MainThreadMarker) {
        let stage = self.stages.get_mut(&id);
        if let Some(stage) = stage.filter(|stage| stage.reel.is_some()) {
            stage.is_dropped = true;
            self.step(Event::Stop(id), mtm);
        }
    }

    /// 中断した録画が止まった。
    fn dropped(&mut self, id: Id, job: Job, mtm: MainThreadMarker) {
        thread::spawn(move || job.discard());
        self.step(Event::Stored(id), mtm);
        if self.is_for_agent(id) {
            self.end_take(id, Err(agent::DROPPED.into()));
        }
        self.close(id);
        self.leave_if_asked(mtm);
    }

    fn is_dropped(&self, id: Id) -> bool {
        self.stages.get(&id).is_some_and(|stage| stage.is_dropped)
    }

    fn store(&mut self, id: Id, mtm: MainThreadMarker) {
        let is_dropped = self.is_dropped(id);
        let Some(job) = self.finish(id) else {
            return self.step(Event::Stored(id), mtm);
        };
        if is_dropped {
            return self.dropped(id, job, mtm);
        }
        if self.is_for_agent(id) {
            let service = self.service.clone();
            thread::spawn(move || {
                let taken = store::keep(&service, &job).map_err(|error| agent::why(&error));
                post(Signal::AgentStored(id, taken));
            });
            return;
        }
        let wait = match job.format {
            Format::Gif => Some(Notice::Converting),
            Format::Mp4 => job.is_cut().then_some(Notice::Joining),
        };
        if let Some(wait) = wait {
            let thumbnail = Thumbnail::of(&job.shot.file);
            self.say(id, &wait, thumbnail.as_ref(), mtm);
        }
        let service = self.service.clone();
        thread::spawn(move || {
            let progress = |value| post(Signal::Progress(id, value));
            let stored = store::store(&service, job, id, progress);
            post(Signal::Stored(id, stored));
        });
    }

    fn stored(&mut self, id: Id, stored: Stored, mtm: MainThreadMarker) {
        self.step(Event::Stored(id), mtm);
        match stored {
            Ok(saved) => {
                let clip = saved.clip;
                clip.copy();
                let settings = self.service.settings();
                let (plays, sound) = if store::is_image(&clip.file) {
                    (settings.plays_sound, Sound::Shutter)
                } else {
                    (settings.plays_video_sound, Sound::End)
                };
                if plays {
                    system::play(sound);
                }
                let note = if saved.fell_back {
                    Some(Note::FellBack)
                } else {
                    let cut = self.stages.get(&id).and_then(|stage| stage.cut);
                    cut.map(Note::Cut)
                };
                self.saved(id, &clip, note, mtm);
                self.refresh();
                self.leave_if_asked(mtm);
            }
            Err(unsaved) => {
                // 終了を頼まれていても、残った録画を知らせるために続ける。
                self.stay(mtm);
                if let Some(first) = unsaved.first() {
                    self.not_saved(id, first, mtm);
                }
                self.unsaved.extend(unsaved);
                self.unsaved_changed();
            }
        }
    }

    fn saved(&mut self, id: Id, clip: &Clip, note: Option<Note>, mtm: MainThreadMarker) {
        let file = &clip.file;
        let notice = Notice::Saved { file, note };
        self.say(id, &notice, clip.thumbnail.as_ref(), mtm);
    }

    fn not_saved(&mut self, id: Id, unsaved: &Unsaved, mtm: MainThreadMarker) {
        let notice = Notice::Unsaved {
            file: &unsaved.file,
        };
        self.say(id, &notice, unsaved.thumbnail.as_ref(), mtm);
    }

    /// 1枚も撮れなかった、または書けなかった。
    fn failed(&mut self, id: Id, trouble: &Trouble, mtm: MainThreadMarker) {
        let is_dropped = self.is_dropped(id);
        let job = self.finish(id);
        self.session.on(Event::Ended(id));
        if let Some(job) = job.filter(|_| is_dropped) {
            return self.dropped(id, job, mtm);
        }
        self.session.on(Event::Stored(id));
        let is_agent = self.is_for_agent(id);
        if is_agent {
            self.end_take(id, Err(agent::why(trouble)));
        }
        if self.quits.is_none() && !is_agent && permission::is_allowed() {
            self.say(id, &Notice::NotRecorded { trouble }, None, mtm);
            return;
        }
        self.close(id);
        if self.quits.is_some() {
            self.leave_if_asked(mtm);
        } else if !is_agent {
            windows::show_permission(&self.app);
        }
    }

    /// `id` の録画を、エージェントかコマンドが頼んだか。
    fn is_for_agent(&self, id: Id) -> bool {
        self.takes.get(&id).is_some_and(Take::is_going)
    }

    fn agent_records(&mut self, wish: Wish, mtm: MainThreadMarker) {
        let screens = Screen::all(mtm);
        let screen = screens.iter().find(|one| one.display == wish.display);
        let refusal = if !agent::is_open(wish.door) {
            agent::CLOSED
        } else if self.takes.values().any(Take::is_going)
            || self.session.is_selecting()
            || self.quits.is_some()
        {
            "ShoClip is busy with another capture. Try again when it’s finished."
        } else if let Some(screen) = screen {
            if let Some(Action::Start(id)) = self.session.on(Event::Asked) {
                // 同じ相手が次を始めたら、前のものはもう受け取りに来ない。
                self.takes.retain(|_, take| take.owner != wish.owner);
                let region = wish.region;
                self.takes.insert(id, Take::new(wish));
                self.record(id, *screen, region, mtm);
            }
            return;
        } else {
            "The display is no longer connected. List the displays again."
        };
        let _ = wish.begun.send(Err(refusal.into()));
    }

    /// 撮っている途中なら、止めて捨てる。受付をやめたときは、次に許した相手にも渡さないように、前に撮ったものも忘れる。
    fn agent_leaves(&mut self, owner: Option<Owner>, mtm: MainThreadMarker) {
        let is_leaving = |take: &Take| owner.is_none_or(|owner| take.owner == owner);
        self.takes
            .retain(|_, take| take.is_going() || !is_leaving(take));
        let going = self.takes.iter_mut().filter(|(_, take)| is_leaving(take));
        let going = going.map(|(id, take)| {
            take.leave();
            *id
        });
        for id in going.collect::<Vec<_>>() {
            self.step(Event::Stop(id), mtm);
        }
    }

    fn agent_stops(
        &mut self,
        (door, owner): (u64, Owner),
        now: bool,
        done: Sender<Taken>,
        mtm: MainThreadMarker,
    ) {
        let take = self.takes.iter_mut().find(|(_, take)| take.owner == owner);
        if !agent::is_open(door) || take.as_ref().is_some_and(|(_, take)| take.is_left()) {
            let _ = done.send(Err(agent::CLOSED.into()));
            return;
        }
        let Some((id, take)) = take else {
            let _ = done.send(Err(
                "Nothing to stop. Call start_recording first. A recording that the user, a command, or \
                 another agent started can’t be stopped from here."
                    .into(),
            ));
            return;
        };
        let (id, is_going, stops) = (*id, take.is_going(), take.stops(now));
        take.wait(done);
        if !is_going {
            self.takes.remove(&id);
        } else if stops {
            self.step(Event::Stop(id), mtm);
        }
    }

    fn end_take(&mut self, id: Id, taken: Taken) {
        let Some(mut take) = self.takes.remove(&id) else {
            return;
        };
        if take.is_left() {
            if let Ok(file) = taken {
                thread::spawn(move || fs::remove_file(file));
            }
            return;
        }
        take.end(taken);
        // コマンドには、もう渡した。
        if matches!(take.owner, Owner::Agent(_)) {
            self.takes.insert(id, take);
        }
    }

    fn agent_stored(&mut self, id: Id, taken: Taken, mtm: MainThreadMarker) {
        self.step(Event::Stored(id), mtm);
        self.close(id);
        self.end_take(id, taken);
        self.leave_if_asked(mtm);
    }

    fn press(&mut self, id: Id, press: Press, mtm: MainThreadMarker) {
        // 渡した後のキーは、渡した先のアプリのもの。
        if !matches!(press, Press::Over | Press::Given)
            && self.stages.get(&id).is_some_and(|stage| stage.can_escape)
        {
            self.touched = Some(Instant::now());
        }
        match press {
            Press::Stop => self.step(Event::Stop(id), mtm),
            Press::Cancel => self.drop_reel(id, mtm),
            Press::Grab
            | Press::Carry(_)
            | Press::Stretch(..)
            | Press::Size(..)
            | Press::Zoom(_)
            | Press::Grow
            | Press::Release => {
                if let Some(stage) = self.stages.get_mut(&id) {
                    pull(stage, press);
                }
            }
            // スペースの扱いは、`settle` が決める。
            Press::Over => {}
            Press::Close => self.close(id),
            Press::Reveal => {
                if let Some(file) = self.stages.get(&id).and_then(|stage| stage.file.clone()) {
                    thread::spawn(move || {
                        if file.is_file() {
                            post(Signal::Reveal(file));
                        }
                    });
                }
                self.close(id);
            }
            Press::Play | Press::Seek(_) => {
                if let Some(stage) = self.stages.get_mut(&id) {
                    play(stage, press);
                }
            }
            Press::SaveElsewhere => self.save_elsewhere(Some(id), mtm),
            Press::Trash => {
                if let Some(hud) = self.hud(id) {
                    hud.pause();
                }
                // 続けて押したら、次の知らせのものを入れる。
                if let Some(stage) = self.stages.get_mut(&id)
                    && std::mem::take(&mut stage.can_trash)
                    && let Some(file) = stage.file.clone()
                {
                    thread::spawn(move || post(Signal::Trashed(id, disk::trash(&file))));
                }
            }
            Press::Taken => {
                if let Some(hud) = self.hud(id) {
                    hud.pause();
                }
                self.is_carrying = true;
            }
            Press::Given => {
                self.is_carrying = false;
                self.close(id);
            }
            Press::Returned => self.is_carrying = false,
        }
    }

    fn trashed(&mut self, id: Id, is_done: bool, mtm: MainThreadMarker) {
        if is_done {
            self.close(id);
            // メニューの「前回の画像を Finder に表示」を片付ける。
            return self.look(|_| None);
        }
        let Some(stage) = self.stages.get(&id) else {
            return;
        };
        if let Some(file) = stage.file.clone() {
            let thumbnail = stage.thumbnail.clone();
            let notice = Notice::Saved {
                file: &file,
                note: Some(Note::NotTrashed),
            };
            self.say(id, &notice, thumbnail.as_ref(), mtm);
        }
    }

    /// 前回のものがまだあるかを、別のスレッドで見る。あれば、`next` の知らせを送る。
    fn look(&self, next: impl FnOnce(PathBuf) -> Option<Signal> + Send + 'static) {
        let service = self.service.clone();
        thread::spawn(move || {
            let last = service.look();
            let is_there = last.is_some();
            post(Signal::Looked { is_there });
            if let Some(signal) = last.and_then(next) {
                post(signal);
            }
        });
    }

    /// 残っているものを、選んでもらったフォルダにすべて移す。`from` は、頼まれた知らせ。
    fn save_elsewhere(&mut self, from: Option<Id>, mtm: MainThreadMarker) {
        if self.is_picking {
            // 選ぶ画面が、ほかの窓の後ろに隠れている。
            desktop::activate(mtm);
        }
        if self.unsaved.is_empty() || self.is_picking || self.is_moving {
            return;
        }
        // 移した結果は、頼まれた知らせと同じ所に出す。
        self.moves_at = from.and_then(|id| {
            let mut stage = self.stages.remove(&id)?;
            stage.clear();
            Some(stage)
        });
        self.is_picking = true;
        let desktop = Desktop::new(&self.app);
        let button = &self.service.texts().screen.save_here;
        thread::spawn(move || {
            let start = desktop.movies().unwrap_or_default();
            post(Signal::Picked(desktop.pick_folder(&start, button)));
        });
    }

    fn picked(&mut self, folder: Option<PathBuf>) {
        self.is_picking = false;
        let Some(folder) = folder else { return };
        self.is_moving = true;
        let (service, unsaved) = (self.service.clone(), self.unsaved.clone());
        thread::spawn(move || post(Signal::Moved(store::move_all(&service, &unsaved, &folder))));
    }

    fn moved(&mut self, moved: Moved, mtm: MainThreadMarker) {
        self.is_moving = false;
        self.unsaved.retain(|one| !moved.done.contains(&one.file));
        self.unsaved_changed();
        if moved.failed.is_some() {
            self.stay(mtm);
        }
        // 移し終えたものの、「保存できませんでした」を片付ける。
        let is_done = |stage: &Stage| {
            stage
                .file
                .as_ref()
                .is_some_and(|file| moved.done.contains(file))
        };
        self.stages.retain(|_, stage| !is_done(stage));
        let id = self.session.fresh();
        self.stages
            .insert(id, self.moves_at.take().unwrap_or_default());
        if let Some(clip) = &moved.last {
            clip.copy();
        }
        match (moved.failed, &moved.last) {
            (Some(unsaved), _) => self.not_saved(id, &unsaved, mtm),
            (None, Some(clip)) => self.saved(id, clip, None, mtm),
            (None, None) => self.say(id, &Notice::Lost, None, mtm),
        }
        self.leave_if_asked(mtm);
    }

    fn unsaved_changed(&mut self) {
        HAS_UNSAVED.store(!self.unsaved.is_empty(), Ordering::Relaxed);
        self.refresh();
    }

    /// 撮った範囲のそばに出す。それが分からなければ、メニューバーの下に出す。ほかの知らせとは、横に並べる。
    fn say(
        &mut self,
        id: Id,
        notice: &Notice<'_>,
        thumbnail: Option<&Thumbnail>,
        mtm: MainThreadMarker,
    ) {
        let stage = self.stages.entry(id).or_default();
        stage.clear();
        let spot = stage.spot;
        let screens = Screen::all(mtm);
        // 録画していたディスプレイが、抜かれていることがある。
        let place = stage
            .place
            .filter(|(screen, _)| screens.iter().any(|one| one.display == screen.display));
        let below_menu = || {
            let screen = *screens.first()?;
            let corner = Rect::new(screen.area.right(), screen.area.y, 0.0, 0.0);
            Some((screen, corner))
        };
        let Some((screen, region)) = place.or_else(below_menu) else {
            return self.close(id);
        };
        let text = notice.text(
            self.service.texts(),
            &self.service.settings().trash_shortcut,
        );
        let message = notice.message(&text, thumbnail);
        let can_play = message.film.is_some();
        let content = Content::Message(message);
        let press = Rc::new(press(id));
        let hud = Hud::show(
            &screen,
            region,
            Place::Beside(spot),
            &self.others(id),
            &content,
            press,
            mtm,
        );
        self.notices += 1;
        let said = notice.can_close().then(Instant::now);
        if let Some(seconds) = notice.seconds(self.service.settings().closes_after) {
            let expired = Signal::Expired(id, self.notices);
            post_after(Duration::from_secs(seconds.into()), expired);
        }
        if said.is_some() {
            self.touched = said;
            // 後から出た知らせを閉じるつもりの Esc で、録画を失わせない。
            let reels = self.stages.values_mut().filter_map(|one| one.reel.as_mut());
            reels.for_each(|reel| reel.held = None);
        }
        if let Some(stage) = self.stages.get_mut(&id) {
            stage.hud = Some(hud);
            stage.notice = self.notices;
            stage.said = said;
            stage.can_escape = notice.can_close();
            stage.can_trash = matches!(notice, Notice::Saved { .. });
            stage.can_play = can_play;
            stage.file = notice.files().first().cloned();
            stage.thumbnail = thumbnail.cloned();
        }
    }

    /// 知らせを片付ける。撮影も終わっていれば、忘れる。
    fn close(&mut self, id: Id) {
        if self.session.phase(id).is_none() {
            self.stages.remove(&id);
        } else if let Some(stage) = self.stages.get_mut(&id) {
            stage.clear();
        }
    }

    /// `escaped_reel` の録画を中断する。なければ、撮り終えた知らせを1つ閉じる。
    fn escape(&mut self, mtm: MainThreadMarker) {
        if !self.caught.escape {
            return;
        }
        if let Some(id) = self.droppable {
            self.drop_reel(id, mtm);
        } else if let Some(id) = self.front(|stage| stage.can_escape) {
            self.close(id);
            self.touched = Some(Instant::now());
        }
    }

    /// Esc で中断する録画。停止ボタンか、中断するボタンか、赤い枠に、マウスを載せているもの。なければ、始めてから
    /// ほかのアプリを使っていないもの。使い始めたら、Esc は使っているアプリのもの。載せたまま文字を打ち始めたときも、
    /// マウスを動かすまで受け取らない。使っているアプリの Esc で、録画を失わせない。
    fn escaped_reel(&self) -> Option<Id> {
        let is_on_notice =
            |stage: &Stage| stage.can_escape && stage.hud.as_ref().is_some_and(Hud::has_mouse);
        if self.stages.values().any(is_on_notice) {
            return None;
        }
        let find = |since: fn(&Stage, &Reel) -> Option<Duration>| {
            let is_used = |stage: &Stage| {
                let since = stage.reel.as_ref().and_then(|reel| since(stage, reel));
                since.is_some_and(|since| typing::since_key() > since)
            };
            self.stages
                .iter()
                .rfind(|(_, stage)| is_used(stage))
                .map(|(id, _)| *id)
        };
        find(|stage, _| stage.huds().find_map(Hud::since_pointed))
            .or_else(|| find(|_, reel| reel.frame.since_pointed()))
            .or_else(|| {
                let is_held = |stage: &Stage| {
                    let held = stage.reel.as_ref().and_then(|reel| reel.held);
                    held.is_some_and(keys::is_unused_since)
                };
                let last = self.stages.iter().rfind(|(_, stage)| is_held(stage));
                last.map(|(id, _)| *id)
            })
    }

    /// 撮り終えた知らせのものを、1つゴミ箱に入れる。
    fn trash_key(&mut self, mtm: MainThreadMarker) {
        if self.caught.trash.is_some()
            && let Some(id) = self.front(|stage| stage.can_trash)
        {
            self.press(id, Press::Trash, mtm);
        }
    }

    /// `can` の知らせにマウスを載せているか。載せたまま文字を打ち始めたら、マウスを動かすまで受け取らない。使っている
    /// アプリで、スペースが打てなくなる。
    fn is_pointed(&self, can: fn(&Stage) -> bool) -> bool {
        let pointed = self.stages.values().filter(|stage| can(stage));
        let mut pointed = pointed.filter_map(|stage| stage.hud.as_ref()?.since_pointed());
        let freed = self.space.freed.map_or(Duration::MAX, |at| at.elapsed());
        pointed.any(|pointed| self.space.is_down || typing::since_key() > pointed.min(freed))
    }

    fn space(&mut self, is_down: bool, mtm: MainThreadMarker) {
        let was_down = std::mem::replace(&mut self.space.is_down, is_down);
        if !is_down {
            self.space.freed = Some(Instant::now());
        } else if !was_down && let Some(id) = self.front(|stage| stage.can_play) {
            self.press(id, Press::Play, mtm);
        }
    }

    /// マウスを載せていなくても、Esc などを、使っているアプリより先に受け取る知らせか。出してから `FRESH` の間と、
    /// ほかのアプリを使い始めるまで。出したままの知らせに、使っているアプリのキーを取らせない。
    fn is_first(&self, stage: &Stage) -> bool {
        self.is_unused || stage.said.is_some_and(|said| said.elapsed() < FRESH)
    }

    /// キーを受け取る知らせ。マウスが載っているものを先に、なければ、後に出したものにする。
    fn front(&self, can: fn(&Stage) -> bool) -> Option<Id> {
        let has_mouse = |stage: &Stage| stage.hud.as_ref().is_some_and(Hud::has_mouse);
        let stages = self.stages.iter().filter(|(_, stage)| can(stage));
        let front = stages
            .filter(|(_, stage)| has_mouse(stage) || self.is_first(stage))
            .max_by_key(|(_, stage)| (has_mouse(stage), stage.notice));
        front.map(|(id, _)| *id)
    }

    fn expired(&mut self, id: Id, notice: u64) {
        let Some(stage) = self.stages.get(&id).filter(|stage| stage.notice == notice) else {
            return;
        };
        if stage.was_played {
            return;
        }
        if stage.grabbed.is_some() || stage.hud.as_ref().is_some_and(Hud::is_used) {
            post_after(Duration::from_secs(1), Signal::Expired(id, notice));
        } else {
            self.close(id);
        }
    }

    fn refresh(&mut self) {
        self.has_last = self.service.last().is_some();
        tray::refresh_menu(&self.app, self.face);
    }

    /// 録画中なら、止めて保存してから終わる。
    fn quit(&mut self, mtm: MainThreadMarker) {
        self.quits = Some(Instant::now());
        self.step(Event::Cancel, mtm);
        if self.is_busy() {
            self.stop_all(mtm);
            post_after(LEAVE_LIMIT, Signal::GiveUp);
        } else {
            self.leave_if_asked(mtm);
        }
    }

    /// 終わるのをやめる。残ったものを知らせるために続ける。
    fn stay(&mut self, mtm: MainThreadMarker) {
        self.quits = None;
        leave::stay(&self.app, mtm);
    }

    /// 保存を待たずに終わる。撮ったものは、キャッシュのフォルダに残る。
    fn give_up(&self, mtm: MainThreadMarker) {
        if self
            .quits
            .is_some_and(|asked| asked.elapsed() >= LEAVE_LIMIT)
        {
            leave::leave(&self.app, mtm);
        }
    }

    fn leave_if_asked(&self, mtm: MainThreadMarker) {
        if self.quits.is_some() && !self.is_busy() {
            leave::set_busy(false);
            leave::leave(&self.app, mtm);
        }
    }
}

fn is_full(shot: &Shot) -> bool {
    let folder = shot.file.parent();
    folder
        .and_then(disk::free)
        .is_some_and(|bytes| bytes < SPARE_BYTES)
}

/// 撮影範囲を動かすか、範囲や知らせの写真の大きさを変える。
fn play(stage: &mut Stage, press: Press) {
    let Some(hud) = &stage.hud else { return };
    match press {
        Press::Play => hud.play(),
        Press::Seek(to) => hud.seek(to),
        _ => return,
    }
    stage.was_played = true;
}

fn pull(stage: &mut Stage, press: Press) {
    match press {
        Press::Grab => stage.grab(),
        Press::Carry(by) => stage.carry(by),
        Press::Stretch(side, by) => stage.stretch(side, by),
        Press::Size(side, by) => stage.size(side, by),
        Press::Zoom(by) => {
            if let Some(hud) = &stage.hud {
                hud.zoom(by);
            }
        }
        Press::Grow => {
            if let Some(hud) = &stage.hud {
                hud.grow();
            }
        }
        Press::Release => stage.release(),
        _ => {}
    }
}

fn press(id: Id) -> impl Fn(Press) {
    move |press| post(Signal::Press(id, press))
}
