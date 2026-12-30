//! 録画の進行。状態の遷移は `shoclip_core::session` が決め、ここは、決まったことを行う。
//!
//! 画面の部品はメインスレッドでしか使えないので、起きたことはすべて [`post`] で集め、順に処理する。

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

use dispatch2::{DispatchQueue, DispatchTime};
use objc2::MainThreadMarker;
use objc2_app_kit::NSWorkspace;
use shoclip_core::geometry::{Point, Rect, frame, still};
use shoclip_core::limits::{SPARE_BYTES, longest};
use shoclip_core::motion::{FRAMES, Motion};
use shoclip_core::name;
use shoclip_core::session::{Action, Event, Id, Kind, Session, State};
use shoclip_core::settings::Format;
use shoclip_core::trouble::Trouble;
use shoclip_mac::capture::{self, Recording, Shot};
use shoclip_mac::field::{self, Target};
use shoclip_mac::overlay::{Choice, Content, Frame, Hud, Press, Screen, Selection, Spot};
use shoclip_mac::thumbnail::Thumbnail;
use shoclip_mac::{disk, permission};
use shoclip_service::{Service, System};
use tauri::AppHandle;

use crate::agent::{self, Take, Taken, Wish};
use crate::leave;
use crate::notice::{Cut, Note, Notice};
use crate::store::{self, Clip, Job, Moved, Stored, Unsaved, is_image};
use crate::system::{self, Desktop};
use crate::{tray, windows};

/// 起きたこと。
pub enum Signal {
    Session(Event),
    Chosen(Choice),
    Ended(Id, Result<(), Trouble>),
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
    /// 前回のものを使う用意ができた
    Opened(Clip, Use),
    /// 撮ったものを、使っているアプリの入力欄に貼ってよいかが分かった。番号は、クリップボードに入れたときのもの
    Judged(u64, Clip, Option<Note>, Option<Target>),
    /// エージェント用のコマの画像ができた。番号は、頼んだときのもの。貼る先があれば、そこに貼る
    Framed(u64, Clip, Vec<PathBuf>, Option<Target>),
    Tick(Id),
    /// 処理中のカニを、次の形にする
    Move,
    Expired(u64),
    Press(Press),
    /// 知らせを出している間に、Esc が押された
    Escape,
    SaveElsewhere,
    CopyLast,
    CopyLastForAgent,
    RevealLast,
    /// メニューバーのアイコンにマウスが載った
    Pointed,
    Refresh,
    Show(fn(&AppHandle)),
    /// 撮っているものがなくなったら、開き直す
    Restart,
    /// エージェントが画像を撮り始めた、または撮り終えた
    AgentShoots(bool),
    AgentRecords(Wish, Sender<Result<(), String>>),
    AgentStops(u64, Sender<Taken>),
    /// エージェントの受付をやめた
    AgentLeaves,
    /// エージェントが頼んだ録画を、置き終えた
    AgentStored(Id, Taken),
    Quit,
    /// 終了を頼まれてから、待つ限りの時間がたった
    GiveUp,
}

/// 終了を頼まれてから、保存を待つ長さ。保存先が応答しないと、いつまでも終われない。
const LEAVE_LIMIT: Duration = Duration::from_secs(60);

/// 前回のものですること。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
    Copy,
    /// 知らせのボタンから頼まれたら、同じ場所に次の知らせを出す
    CopyForAgent {
        is_beside: bool,
    },
    Reveal,
}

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
        frame: None,
        hud: None,
        notice: 0,
        can_escape: false,
        place: None,
        spot: None,
        grabbed: None,
        job: None,
        recording: None,
        began: None,
        cut: None,
        aim: None,
        copying: 0,
        unsaved: Vec::new(),
        framing: 0,
        motion: None,
        is_picking: false,
        is_moving: false,
        has_last: false,
        quits: None,
        restarts: false,
        take: None,
    };
    CONTROL.set(Some(control));
    post(Signal::Pointed);
}

/// いつも後で処理する。画面の部品を片付けている途中で、別のことを始めない。
pub fn post(signal: Signal) {
    DispatchQueue::main().exec_async(move || run(signal));
}

fn post_after(wait: Duration, signal: Signal) {
    if let Ok(when) = DispatchTime::try_from(wait) {
        let _ = DispatchQueue::main().after(when, move || run(signal));
    }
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

struct Control {
    app: AppHandle,
    service: Arc<Service>,
    session: Session,
    selection: Option<Selection>,
    frame: Option<Frame>,
    hud: Option<Hud>,
    /// 今の知らせの番号。前の知らせのための時間切れで、今の知らせを消さない
    notice: u64,
    /// 今の知らせを、Esc で閉じられるか
    can_escape: bool,
    /// 知らせを出す場所
    place: Option<(Screen, Rect)>,
    /// 利用者が、停止ボタンか知らせを動かした先。次に撮るまで使う
    spot: Option<Spot>,
    /// 撮影範囲をつかんだときの、範囲と停止ボタンの場所
    grabbed: Option<(Rect, Spot)>,
    job: Option<Job>,
    recording: Option<Recording>,
    began: Option<Instant>,
    /// 頼まれる前に止めた理由
    cut: Option<Cut>,
    /// 撮り終えたときに手前にあった、添付できるアプリ
    aim: Option<Target>,
    /// 今作っているエージェント用のコピーの番号。後からほかのものをコピーしたら、古いほうは入れない
    copying: u64,
    unsaved: Vec<Unsaved>,
    /// 作っている途中の、エージェント用のコピーの数
    framing: u32,
    /// 処理中のカニの動き
    motion: Option<Motion>,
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
    /// エージェントが頼んだ録画
    take: Option<Take>,
}

impl Control {
    fn on(&mut self, signal: Signal, mtm: MainThreadMarker) {
        match signal {
            Signal::Session(event) => self.step(event, mtm),
            Signal::Chosen(Choice::Cancel) => self.step(Event::Cancel, mtm),
            Signal::Chosen(Choice::Region(screen, region)) => {
                self.place = Some((screen, region));
                self.spot = None;
                self.step(Event::Selected, mtm);
            }
            Signal::Ended(id, Ok(())) => self.step(Event::Ended(id), mtm),
            Signal::Ended(id, Err(reason)) => {
                if self.session.is_taking(id) {
                    self.failed(id, &reason, mtm);
                }
            }
            Signal::NotShot(id, reason) => self.failed(id, &reason, mtm),
            Signal::Progress(id, value) => {
                if self.session.state() == (State::Storing { id })
                    && let Some(hud) = &self.hud
                {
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
            Signal::Opened(clip, wanted) => self.opened(clip, wanted, mtm),
            Signal::Judged(copying, clip, note, target) => {
                // 待つ間に次のものを撮り始めていたら、邪魔をしない。
                if copying == self.copying && self.session.state() == State::Idle {
                    self.judged(clip, note, target, mtm);
                }
            }
            Signal::Framed(copying, clip, frames, target) => {
                self.framed(copying, &clip, &frames, target, mtm);
            }
            Signal::Tick(id) => self.tick(id, mtm),
            Signal::Move => self.animate(),
            Signal::Expired(notice) => self.expired(notice),
            Signal::Press(press) => self.press(press, mtm),
            Signal::Escape => {
                if self.can_escape {
                    self.close_notice_if_idle();
                }
            }
            Signal::SaveElsewhere => self.save_elsewhere(mtm),
            Signal::CopyLast => self.look(Some(Use::Copy)),
            Signal::CopyLastForAgent => self.look(Some(Use::CopyForAgent { is_beside: false })),
            Signal::RevealLast => self.look(Some(Use::Reveal)),
            Signal::Pointed => self.look(None),
            Signal::Refresh => self.refresh(),
            Signal::Show(show) => show(&self.app),
            Signal::Restart => self.restarts = true,
            Signal::AgentShoots(true) => self.framing += 1,
            Signal::AgentShoots(false) => self.framing -= 1,
            Signal::AgentRecords(wish, begun) => self.agent_records(&wish, begun, mtm),
            Signal::AgentStops(door, done) => self.agent_stops(door, done, mtm),
            Signal::AgentLeaves => self.agent_leaves(mtm),
            Signal::AgentStored(id, taken) => self.agent_stored(id, taken, mtm),
            Signal::Quit => self.quit(mtm),
            Signal::GiveUp => self.give_up(mtm),
        }
        leave::set_busy(self.is_busy());
        if self.restarts && self.session.state() == State::Idle && !self.is_busy() {
            self.app.request_restart();
        }
        let (works, now) = (self.is_working(), Instant::now());
        if let Some(motion) = &mut self.motion {
            motion.set(works, now);
        } else if works && moves() {
            self.motion = Some(Motion::start(now));
            post_after(Motion::wait(), Signal::Move);
        }
    }

    /// 撮ったものを処理しているか。録画中は、赤いカニで示すので含めない。
    fn is_working(&self) -> bool {
        self.is_moving || self.framing > 0 || matches!(self.session.state(), State::Storing { .. })
    }

    /// 動き出すのはいつも、次の形の知らせを1つだけ出しているとき。
    fn animate(&mut self) {
        let Some(motion) = self.motion else { return };
        let frame = motion.frame(Instant::now());
        // 前の動きが止まる前に、次の録画が始まった。
        let hides = self.recording.is_some();
        match frame {
            Some(_) if hides => {}
            Some(frame) => {
                tray::show_moving(&self.app, frame);
                if let Some(hud) = &self.hud {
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
        self.is_moving || !matches!(self.session.state(), State::Idle | State::Selecting { .. })
    }

    fn step(&mut self, event: Event, mtm: MainThreadMarker) {
        // 許可がないと、選んでも撮れない。先に許可を頼む。
        if matches!(event, Event::Shortcut(_))
            && self.session.state() == State::Idle
            && !permission::is_allowed()
        {
            windows::show_permission(&self.app);
            return;
        }
        match self.session.on(event) {
            Some(Action::ShowSelection(kind)) => {
                self.close_notice();
                self.selection = None;
                if let Some(target) = self.target() {
                    // Electron のアプリは、初めて聞かれてから部品をそろえ始める。撮る前に聞いておく。
                    thread::spawn(move || system::takes(target));
                }
                let texts = &self.service.texts().screen;
                let hint = match kind {
                    Kind::Video => &texts.record,
                    Kind::Image => &texts.shoot,
                };
                let choose = |choice| post(Signal::Chosen(choice));
                self.selection = Some(Selection::show(&[hint, &texts.cancel], choose, mtm));
            }
            Some(Action::HideSelection) => self.selection = None,
            Some(Action::Start(id)) => self.record(id, mtm),
            Some(Action::Shoot(id)) => self.shoot(id),
            Some(Action::ShowTime(id)) => {
                self.began = Some(Instant::now());
                if let Some(take) = &mut self.take {
                    take.begin();
                }
                self.tick(id, mtm);
            }
            Some(Action::Stop(_)) => {
                if let Some(recording) = &self.recording {
                    recording.stop();
                }
            }
            Some(Action::Store(id)) => self.store(id, mtm),
            None => {}
        }
    }

    fn record(&mut self, id: Id, mtm: MainThreadMarker) {
        self.selection = None;
        let Some((screen, region)) = self.place else {
            return;
        };
        let settings = self.service.settings();
        let is_agent = self.is_for_agent();
        let format = if is_agent {
            Format::Mp4
        } else {
            settings.format
        };
        let shot = Shot {
            display: screen.display,
            frame: frame(region, screen.scale),
            rate: if is_agent {
                settings.mp4_rate
            } else {
                settings.rate()
            },
            file: self.service.files().recording(id, "mp4"),
        };
        let stem = name::stem(jiff::ZonedDateTime::now().datetime());
        self.job = Some(Job {
            shot: shot.clone(),
            format,
            stem,
        });
        self.cut = None;
        self.began = None;
        if !is_agent {
            self.copying += 1;
        }
        if is_full(&shot) {
            return self.failed(id, &Trouble::Full, mtm);
        }
        // 録画から外すアプリとして見つかるように、撮り始める前に出す。
        let press: Rc<dyn Fn(Press)> = Rc::new(press);
        self.frame = Some(Frame::show(&screen, region, &press, mtm));
        let content = Content::Recording {
            time: "0:00",
            shortcut: &settings.shortcut.to_string(),
            stop: &self.service.texts().screen.stop,
            carry: &self.service.texts().screen.carry,
        };
        self.hud = Some(Hud::show(&screen, region, None, &content, press, mtm));
        tray::start_recording(&self.app);
        tray::show_recording(&self.app, "0:00");
        self.recording = Some(capture::start(shot, move |notice| match notice {
            capture::Notice::Started => post(Signal::Session(Event::Started(id))),
            capture::Notice::Ended(result) => post(Signal::Ended(id, result.map(|_| ()))),
        }));
    }

    fn shoot(&mut self, id: Id) {
        self.selection = None;
        self.aim = self.target();
        self.copying += 1;
        self.cut = None;
        let Some((screen, region)) = self.place else {
            return;
        };
        let service = self.service.clone();
        thread::spawn(move || {
            let frame = still(region, screen.scale);
            let stem = name::stem(jiff::ZonedDateTime::now().datetime());
            post(
                match store::shoot(&service, screen.display, frame, stem, id) {
                    Ok(stored) => Signal::Stored(id, stored),
                    Err(reason) => Signal::NotShot(id, reason),
                },
            );
        });
    }

    /// 経過時間を進める。上限に届いたら止める。
    fn tick(&mut self, id: Id, mtm: MainThreadMarker) {
        let (State::Recording { id: now }, Some(began)) = (self.session.state(), self.began) else {
            return;
        };
        if now != id {
            return;
        }
        let elapsed = began.elapsed();
        let time = format!("{}:{:02}", elapsed.as_secs() / 60, elapsed.as_secs() % 60);
        if let Some(hud) = &self.hud {
            hud.set_time(&time);
        }
        tray::show_recording(&self.app, &time);
        let going = self.take.as_ref().filter(|take| take.is_going());
        let limit = going.map_or(Duration::MAX, |take| take.limit);
        self.cut = self.job.as_ref().and_then(|job| {
            let longest = longest(job.format).min(limit);
            if elapsed >= longest {
                let minutes = longest.as_secs() / 60;
                Some(Cut::Longest { minutes })
            } else {
                is_full(&job.shot).then_some(Cut::Full)
            }
        });
        if self.cut.is_some() {
            self.step(Event::Stop, mtm);
            return;
        }
        let next = Duration::from_secs(elapsed.as_secs() + 1);
        post_after(next.saturating_sub(elapsed), Signal::Tick(id));
    }

    fn grab(&mut self) {
        let spot = self.hud.as_ref().and_then(Hud::spot);
        self.grabbed = self.place.map(|(_, region)| region).zip(spot);
    }

    /// 撮影範囲を、つかんだ所から `by` だけ動かす。停止ボタンも付いていく。
    fn carry(&mut self, by: Point) {
        let (Some((from, spot)), Some((screen, region))) = (self.grabbed, &mut self.place) else {
            return;
        };
        let (Some(frame), Some(recording)) = (&self.frame, &self.recording) else {
            return;
        };
        *region = from.moved(by, screen.size);
        frame.move_to(screen, *region);
        recording.move_to(region.x, region.y);
        if let Some(hud) = &self.hud {
            let (x, y) = (region.x - from.x, region.y - from.y);
            hud.carry(spot, Point { x, y });
        }
    }

    /// 枠と停止ボタンを片付ける。
    fn finish(&mut self) {
        self.grabbed = None;
        self.frame = None;
        self.recording = None;
        self.close_notice();
        tray::stop_recording(&self.app);
    }

    fn store(&mut self, id: Id, mtm: MainThreadMarker) {
        self.finish();
        let Some(job) = self.job.take() else {
            return self.step(Event::Stored(id), mtm);
        };
        if self.is_for_agent() {
            let service = self.service.clone();
            thread::spawn(move || {
                let taken = store::keep(&service, &job).map_err(|error| agent::why(&error));
                post(Signal::AgentStored(id, taken));
            });
            return;
        }
        self.aim = self.target();
        if job.format == Format::Gif {
            let thumbnail = Thumbnail::of(&job.shot.file);
            self.say(&Notice::Converting, thumbnail.as_ref(), mtm);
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
        let aim = self.aim.take();
        match stored {
            Ok(saved) => {
                let clip = saved.clip;
                self.copy(&clip);
                let note = if saved.fell_back {
                    Some(Note::FellBack)
                } else {
                    self.cut.map(Note::Cut)
                };
                if let Some(target) = aim {
                    let copying = self.copying;
                    thread::spawn(move || {
                        let target = system::takes(target).then_some(target);
                        post(Signal::Judged(copying, clip, note, target));
                    });
                } else {
                    self.saved(&clip, note, mtm);
                }
                self.refresh();
                self.leave_if_asked(mtm);
            }
            Err(unsaved) => {
                // 終了を頼まれていても、残った録画を知らせるために続ける。
                self.stay(mtm);
                self.unsaved.push(unsaved.clone());
                self.unsaved_changed();
                self.not_saved(&unsaved, mtm);
            }
        }
    }

    fn saved(&mut self, clip: &Clip, note: Option<Note>, mtm: MainThreadMarker) {
        let file = &clip.file;
        self.say(&Notice::Saved { file, note }, clip.thumbnail.as_ref(), mtm);
    }

    fn not_saved(&mut self, unsaved: &Unsaved, mtm: MainThreadMarker) {
        let notice = Notice::Unsaved {
            file: &unsaved.file,
        };
        self.say(&notice, unsaved.thumbnail.as_ref(), mtm);
    }

    /// 設定で許していれば、手前にある、添付できるアプリ。
    fn target(&self) -> Option<Target> {
        let settings = self.service.settings();
        if !settings.attaches {
            return None;
        }
        system::front().filter(|target| settings.attach_to().contains(&target.place))
    }

    fn judged(
        &mut self,
        clip: Clip,
        note: Option<Note>,
        target: Option<Target>,
        mtm: MainThreadMarker,
    ) {
        match target {
            Some(_) if !is_image(&clip.file) => self.copy_for_agent(clip, target, mtm),
            Some(target) => {
                // 待つ間に、ほかのものをコピーしていることがある。
                self.copy(&clip);
                let files = std::slice::from_ref(&clip.file);
                if !self.attach(target, files, &clip, mtm) {
                    self.saved(&clip, note, mtm);
                }
            }
            None => self.saved(&clip, note, mtm),
        }
    }

    /// クリップボードに入れたものを貼る。手前のアプリが替わっていたら、貼らずに `false` を返す。
    fn attach(
        &mut self,
        target: Target,
        files: &[PathBuf],
        clip: &Clip,
        mtm: MainThreadMarker,
    ) -> bool {
        // 待つ間に設定を切ったときも、ここで外れる。
        if self.target() != Some(target) {
            return false;
        }
        field::paste(target.pid);
        let place = target.place;
        let notice = Notice::Attached { place, files };
        self.say(&notice, clip.thumbnail.as_ref(), mtm);
        true
    }

    /// 1枚も撮れなかった、または書けなかった。
    fn failed(&mut self, id: Id, trouble: &Trouble, mtm: MainThreadMarker) {
        self.finish();
        self.job = None;
        self.session.on(Event::Ended(id));
        self.session.on(Event::Stored(id));
        let is_agent = self.is_for_agent();
        if is_agent {
            self.end_take(Err(agent::why(trouble)));
        }
        if self.quits.is_some() {
            self.leave_if_asked(mtm);
        } else if is_agent {
            // 頼んだエージェントに伝えた。
        } else if permission::is_allowed() {
            self.say(&Notice::NotRecorded { trouble }, None, mtm);
        } else {
            windows::show_permission(&self.app);
        }
    }

    /// 今の録画を、エージェントが頼んだか。
    fn is_for_agent(&self) -> bool {
        self.take.as_ref().is_some_and(Take::is_going)
    }

    fn agent_records(
        &mut self,
        wish: &Wish,
        begun: Sender<Result<(), String>>,
        mtm: MainThreadMarker,
    ) {
        let screens = Screen::all(mtm);
        let screen = screens.iter().find(|one| one.display == wish.display);
        let refusal = if !agent::is_open(wish.door) {
            agent::CLOSED
        } else if self.session.state() != State::Idle || self.quits.is_some() {
            "ShoClip is busy with another capture. Try again when it’s finished."
        } else if let Some(screen) = screen {
            self.close_notice();
            self.place = Some((*screen, wish.region));
            self.spot = None;
            self.take = Some(Take::new(wish.limit, begun));
            return self.step(Event::Asked, mtm);
        } else {
            "The display is no longer connected. Call list_targets again."
        };
        let _ = begun.send(Err(refusal.into()));
    }

    /// 受付をやめたら、次に許した相手にも、前に撮ったものを渡さない。
    fn agent_leaves(&mut self, mtm: MainThreadMarker) {
        match &mut self.take {
            Some(take) if take.is_going() => {
                take.leave();
                self.step(Event::Stop, mtm);
            }
            _ => self.take = None,
        }
    }

    fn agent_stops(&mut self, door: u64, done: Sender<Taken>, mtm: MainThreadMarker) {
        if !agent::is_open(door) || self.take.as_ref().is_some_and(Take::is_left) {
            let _ = done.send(Err(agent::CLOSED.into()));
            return;
        }
        let Some(take) = &mut self.take else {
            let _ = done.send(Err(
                "Nothing to stop. Call start_recording first. If the user is recording, only they can \
                 stop it."
                    .into(),
            ));
            return;
        };
        let is_going = take.is_going();
        take.wait(done);
        if is_going {
            self.step(Event::Stop, mtm);
        } else {
            self.take = None;
        }
    }

    fn end_take(&mut self, taken: Taken) {
        if self.take.take_if(|take| take.is_left()).is_none() {
            if let Some(take) = &mut self.take {
                take.end(taken);
            }
        } else if let Ok(file) = taken {
            thread::spawn(move || fs::remove_file(file));
        }
    }

    fn agent_stored(&mut self, id: Id, taken: Taken, mtm: MainThreadMarker) {
        self.step(Event::Stored(id), mtm);
        self.end_take(taken);
        self.leave_if_asked(mtm);
    }

    fn press(&mut self, press: Press, mtm: MainThreadMarker) {
        match press {
            Press::Stop => self.step(Event::Stop, mtm),
            Press::Grab => self.grab(),
            Press::Carry(by) => self.carry(by),
            Press::Reveal => {
                self.look(Some(Use::Reveal));
                self.close_notice_if_idle();
            }
            Press::CopyForAgent => self.look(Some(Use::CopyForAgent { is_beside: true })),
            Press::SaveElsewhere => self.save_elsewhere(mtm),
            Press::Given => self.close_notice_if_idle(),
            // 運んでいる間の Esc は、macOS がドラッグの取り消しに使う。
            Press::Taken => system::catch_escape(&self.app, false),
            Press::Returned => system::catch_escape(&self.app, self.can_escape),
        }
    }

    /// 前回のものがまだあるかを、別のスレッドで見る。
    fn look(&self, wanted: Option<Use>) {
        let service = self.service.clone();
        thread::spawn(move || {
            let last = service.look();
            let is_there = last.is_some();
            post(Signal::Looked { is_there });
            if let (Some(file), Some(wanted)) = (last, wanted) {
                post(Signal::Opened(Clip::open(file), wanted));
            }
        });
    }

    fn opened(&mut self, clip: Clip, wanted: Use, mtm: MainThreadMarker) {
        match wanted {
            Use::Reveal => system::reveal(&clip.file),
            // 待つ間に次のものを撮り始めたら、それをクリップボードから追い出さない。
            _ if self.is_busy() => {}
            Use::Copy => {
                self.place = None;
                if self.copy(&clip) {
                    let notice = Notice::Copied { file: &clip.file };
                    self.say(&notice, clip.thumbnail.as_ref(), mtm);
                }
            }
            Use::CopyForAgent { is_beside } => {
                if !is_beside {
                    self.place = None;
                }
                self.copy_for_agent(clip, None, mtm);
            }
        }
    }

    fn copy(&mut self, clip: &Clip) -> bool {
        self.copying += 1;
        clip.copy()
    }

    /// 動画と、代表のコマの画像を、一緒にクリップボードに入れる。
    fn copy_for_agent(&mut self, clip: Clip, target: Option<Target>, mtm: MainThreadMarker) {
        self.say(&Notice::MakingFrames, clip.thumbnail.as_ref(), mtm);
        self.copying += 1;
        self.framing += 1;
        let (service, copying) = (self.service.clone(), self.copying);
        thread::spawn(move || {
            let frames = store::frames(&service, &clip.file);
            // 作っている間に、入力欄から離れていることがある。
            let target = target.filter(|target| system::takes(*target));
            post(Signal::Framed(copying, clip, frames, target));
        });
    }

    fn framed(
        &mut self,
        copying: u64,
        clip: &Clip,
        frames: &[PathBuf],
        target: Option<Target>,
        mtm: MainThreadMarker,
    ) {
        self.framing -= 1;
        if copying != self.copying {
            return;
        }
        let files: Vec<_> = std::iter::once(&clip.file).chain(frames).cloned().collect();
        self.copying += 1;
        system::copy(&files.iter().map(PathBuf::as_path).collect::<Vec<_>>());
        if self.session.state() != State::Idle {
            return;
        }
        if !target.is_some_and(|target| self.attach(target, &files, clip, mtm)) {
            let notice = Notice::ForAgent { files: &files };
            self.say(&notice, clip.thumbnail.as_ref(), mtm);
        }
    }

    /// 残っているものを、選んでもらったフォルダにすべて移す。
    fn save_elsewhere(&mut self, mtm: MainThreadMarker) {
        if self.is_picking {
            // 選ぶ画面が、ほかの窓の後ろに隠れている。
            system::activate(mtm);
        }
        if self.unsaved.is_empty() || self.is_picking || self.is_moving {
            return;
        }
        self.close_notice_if_idle();
        self.is_picking = true;
        let desktop = Desktop::new(&self.app);
        thread::spawn(move || {
            let start = desktop.movies().unwrap_or_default();
            post(Signal::Picked(desktop.pick_folder(&start)));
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
        if self.session.state() == State::Idle {
            if let Some(clip) = &moved.last {
                self.copy(clip);
            }
            match (moved.failed, &moved.last) {
                (Some(unsaved), _) => self.not_saved(&unsaved, mtm),
                (None, Some(clip)) => self.saved(clip, None, mtm),
                (None, None) => self.say(&Notice::Lost, None, mtm),
            }
        }
        self.leave_if_asked(mtm);
    }

    fn unsaved_changed(&mut self) {
        HAS_UNSAVED.store(!self.unsaved.is_empty(), Ordering::Relaxed);
        self.refresh();
    }

    /// 撮った範囲のそばに出す。それが分からなければ、メニューバーの下に出す。
    fn say(&mut self, notice: &Notice<'_>, thumbnail: Option<&Thumbnail>, mtm: MainThreadMarker) {
        self.close_notice();
        let below_menu = || {
            let screen = Screen::all(mtm).into_iter().next()?;
            Some((
                screen,
                Rect::new(screen.area.right(), screen.area.y, 0.0, 0.0),
            ))
        };
        // 録画していたディスプレイが、抜かれていることがある。
        let place = self.place.filter(|(screen, _)| {
            let screens = Screen::all(mtm);
            screens.iter().any(|one| one.display == screen.display)
        });
        let Some((screen, region)) = place.or_else(below_menu) else {
            return;
        };
        let text = notice.text(thumbnail, self.service.texts());
        let message = notice.message(&text, thumbnail);
        let content = Content::Message(message);
        let press = Rc::new(press);
        self.hud = Some(Hud::show(&screen, region, self.spot, &content, press, mtm));
        if let Some(seconds) = notice.seconds() {
            post_after(Duration::from_secs(seconds), Signal::Expired(self.notice));
            self.can_escape = true;
            system::catch_escape(&self.app, true);
        }
    }

    fn close_notice(&mut self) {
        self.notice += 1;
        let spot = self.hud.as_ref().and_then(Hud::chosen_spot);
        self.spot = spot.or(self.spot);
        self.hud = None;
        self.can_escape = false;
        system::catch_escape(&self.app, false);
    }

    fn close_notice_if_idle(&mut self) {
        if self.session.state() == State::Idle {
            self.close_notice();
        }
    }

    fn expired(&mut self, notice: u64) {
        if notice != self.notice {
            return;
        }
        if self.hud.as_ref().is_some_and(Hud::is_used) {
            post_after(Duration::from_secs(1), Signal::Expired(notice));
        } else {
            self.close_notice();
        }
    }

    fn refresh(&mut self) {
        self.has_last = self.service.last().is_some();
        if !self.session.is_recording() {
            tray::set_menu(&self.app);
        }
    }

    /// 録画中なら、止めて保存してから終わる。
    fn quit(&mut self, mtm: MainThreadMarker) {
        self.quits = Some(Instant::now());
        if self.is_busy() {
            self.step(Event::Stop, mtm);
            post_after(LEAVE_LIMIT, Signal::GiveUp);
        } else {
            self.leave_if_asked(mtm);
        }
    }

    /// 終わるのをやめる。残ったものを知らせるために続ける。
    fn stay(&mut self, mtm: MainThreadMarker) {
        self.quits = None;
        leave::stay(mtm);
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

/// 動きを減らす設定なら、動かさない。
fn moves() -> bool {
    !NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

fn is_full(shot: &Shot) -> bool {
    let folder = shot.file.parent();
    folder
        .and_then(disk::free)
        .is_some_and(|bytes| bytes < SPARE_BYTES)
}

fn press(press: Press) {
    post(Signal::Press(press));
}
