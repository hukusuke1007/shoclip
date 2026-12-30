//! 録画の進行。状態の遷移は `shoclip_core::session` が決め、ここは、決まったことを行う。
//!
//! 画面の部品はメインスレッドでしか使えないので、起きたことはすべて [`post`] で集め、順に処理する。

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use dispatch2::{DispatchQueue, DispatchTime};
use objc2::MainThreadMarker;
use shoclip_core::geometry::{Rect, frame};
use shoclip_core::limits::longest;
use shoclip_core::name;
use shoclip_core::session::{Action, Event, Id, Session, State};
use shoclip_mac::capture::{self, Recording, Shot};
use shoclip_mac::overlay::{Choice, Content, Frame, Hud, Press, Screen, Selection};
use shoclip_mac::permission;
use shoclip_mac::thumbnail::Thumbnail;
use shoclip_service::{Service, System};
use tauri::AppHandle;

use crate::notice::{Note, Notice};
use crate::store::{self, Job, Stored, Unsaved};
use crate::system::{self, Desktop};
use crate::{tray, windows};

/// 起きたこと。
pub enum Signal {
    Session(Event),
    Chosen(Choice),
    Ended(Id, Result<(), String>),
    Progress(Id, f64),
    Stored(Id, Stored),
    /// 別の場所に保存した。取り消したら `None`
    Moved(Option<Result<PathBuf, ()>>),
    /// エージェント用のコマの画像ができた。番号は、頼んだときの知らせのもの
    Framed(u64, PathBuf, Vec<PathBuf>),
    Tick(Id),
    Expired(u64),
    Press(Press),
    SaveElsewhere,
    CopyLast,
    CopyLastForAgent,
    RevealLast,
    /// メニューバーのアイコンにマウスが載った
    Pointed,
    Refresh,
    #[cfg(feature = "drive")]
    Show(fn(&AppHandle)),
    Quit,
}

thread_local! {
    static CONTROL: RefCell<Option<Control>> = const { RefCell::new(None) };
}
/// メニューを作るときに読む。
static HAS_UNSAVED: AtomicBool = AtomicBool::new(false);

pub fn start(app: &AppHandle, service: Arc<Service>) {
    let has_last = service.last().is_some();
    let control = Control {
        app: app.clone(),
        service,
        session: Session::default(),
        selection: None,
        frame: None,
        hud: None,
        notice: 0,
        place: None,
        job: None,
        recording: None,
        began: None,
        hit_limit: false,
        thumbnail: None,
        unsaved: None,
        has_last,
        quits: false,
    };
    CONTROL.set(Some(control));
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
    /// 知らせを出す場所
    place: Option<(Screen, Rect)>,
    job: Option<Job>,
    recording: Option<Recording>,
    began: Option<Instant>,
    hit_limit: bool,
    thumbnail: Option<Thumbnail>,
    unsaved: Option<Unsaved>,
    /// メニューに「前回の動画」を出しているか
    has_last: bool,
    /// 保存が終わったら終了する
    quits: bool,
}

impl Control {
    fn on(&mut self, signal: Signal, mtm: MainThreadMarker) {
        match signal {
            Signal::Session(event) => self.step(event, mtm),
            Signal::Chosen(Choice::Cancel) => self.step(Event::Cancel, mtm),
            Signal::Chosen(Choice::Region(screen, region)) => {
                self.place = Some((screen, region));
                self.step(Event::Selected, mtm);
            }
            Signal::Ended(id, Ok(())) => self.step(Event::Ended(id), mtm),
            Signal::Ended(id, Err(reason)) => self.failed(id, &reason, mtm),
            Signal::Progress(id, value) => {
                if self.session.state() == (State::Storing { id })
                    && let Some(hud) = &self.hud
                {
                    hud.set_progress(value);
                }
            }
            Signal::Stored(id, stored) => self.stored(id, stored, mtm),
            Signal::Moved(moved) => self.moved(moved, mtm),
            Signal::Framed(notice, clip, frames) => self.framed(notice, &clip, &frames, mtm),
            Signal::Tick(id) => self.tick(id, mtm),
            Signal::Expired(notice) => self.expired(notice),
            Signal::Press(press) => self.press(press, mtm),
            Signal::SaveElsewhere => self.save_elsewhere(),
            Signal::CopyLast => self.copy_last(mtm),
            Signal::CopyLastForAgent => self.copy_for_agent(true, mtm),
            Signal::RevealLast => self.reveal_last(),
            Signal::Pointed => {
                if self.has_last != self.service.last().is_some() {
                    self.refresh();
                }
            }
            Signal::Refresh => self.refresh(),
            #[cfg(feature = "drive")]
            Signal::Show(show) => show(&self.app),
            Signal::Quit => self.quit(mtm),
        }
    }

    fn step(&mut self, event: Event, mtm: MainThreadMarker) {
        // 許可がないと、選んでも撮れない。先に許可を頼む。
        if event == Event::Shortcut
            && self.session.state() == State::Idle
            && !permission::is_allowed()
        {
            windows::show_permission(&self.app);
            return;
        }
        match self.session.on(event) {
            Some(Action::ShowSelection) => {
                self.close_notice();
                self.selection = Some(Selection::show(|choice| post(Signal::Chosen(choice)), mtm));
            }
            Some(Action::HideSelection) => self.selection = None,
            Some(Action::Start(id)) => self.record(id, mtm),
            Some(Action::ShowTime(id)) => {
                self.began = Some(Instant::now());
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
        let shot = Shot {
            display: screen.display,
            frame: frame(region, screen.scale),
            rate: settings.rate(),
            file: self.service.files().recording(id, "mp4"),
        };
        let stem = name::stem(jiff::ZonedDateTime::now().datetime());
        self.job = Some(Job {
            shot: shot.clone(),
            format: settings.format,
            stem,
        });
        self.hit_limit = false;
        self.began = None;
        // 録画から外すアプリとして見つかるように、撮り始める前に出す。
        self.frame = Some(Frame::show(&screen, region, mtm));
        let content = Content::Recording {
            time: "0:00",
            shortcut: &settings.shortcut.to_string(),
        };
        self.hud = Some(Hud::show(&screen, region, &content, Rc::new(press), mtm));
        tray::start_recording(&self.app);
        tray::show_recording(&self.app, "0:00");
        self.recording = Some(capture::start(shot, move |notice| match notice {
            capture::Notice::Started => post(Signal::Session(Event::Started(id))),
            capture::Notice::Ended(result) => post(Signal::Ended(id, result.map(|_| ()))),
        }));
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
        if self
            .job
            .as_ref()
            .is_some_and(|job| elapsed >= longest(job.format))
        {
            self.hit_limit = true;
            self.step(Event::Stop, mtm);
            return;
        }
        let next = Duration::from_secs(elapsed.as_secs() + 1);
        post_after(next.saturating_sub(elapsed), Signal::Tick(id));
    }

    /// 枠と停止ボタンを片付ける。
    fn finish(&mut self) {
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
        self.thumbnail = None;
        if job.format == shoclip_core::settings::Format::Gif {
            self.thumbnail = Thumbnail::of(&job.shot.file);
            self.say(&Notice::Converting, self.place, mtm);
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
        self.thumbnail = stored.thumbnail;
        let folder = self.service.folder_name();
        match stored.result {
            Ok(saved) => {
                system::copy(&[&saved.file]);
                let minutes = longest(self.service.settings().format).as_secs() / 60;
                let note = if saved.fell_back {
                    Some(Note::FellBack)
                } else {
                    self.hit_limit.then_some(Note::Longest { minutes })
                };
                let notice = Notice::Saved {
                    folder: &folder,
                    file: &saved.file,
                    note,
                };
                self.say(&notice, self.place, mtm);
                self.refresh();
                if self.quits {
                    self.app.exit(0);
                }
            }
            Err(unsaved) => {
                // 終了を頼まれていても、残った録画を知らせるために続ける。
                self.quits = false;
                self.set_unsaved(Some(unsaved));
                self.say(&Notice::Unsaved { folder: &folder }, self.place, mtm);
            }
        }
    }

    /// 1枚も撮れなかった、または書けなかった。
    fn failed(&mut self, id: Id, reason: &str, mtm: MainThreadMarker) {
        let is_ours = matches!(
            self.session.state(),
            State::Starting { id: now, .. } | State::Recording { id: now } | State::Stopping { id: now }
                if now == id
        );
        if !is_ours {
            return;
        }
        self.finish();
        self.job = None;
        self.session.on(Event::Ended(id));
        self.session.on(Event::Stored(id));
        if self.quits {
            self.app.exit(0);
        } else if permission::is_allowed() {
            self.thumbnail = None;
            self.say(&Notice::NotRecorded { reason }, self.place, mtm);
        } else {
            windows::show_permission(&self.app);
        }
    }

    fn press(&mut self, press: Press, mtm: MainThreadMarker) {
        match press {
            Press::Stop => self.step(Event::Stop, mtm),
            Press::Reveal => self.reveal_last(),
            Press::CopyForAgent => self.copy_for_agent(false, mtm),
            Press::SaveElsewhere => self.save_elsewhere(),
        }
    }

    fn reveal_last(&mut self) {
        if let Some(file) = self.service.last() {
            system::reveal(&file);
        }
        self.close_notice_if_idle();
    }

    fn copy_last(&mut self, mtm: MainThreadMarker) {
        if let Some(file) = self.service.last()
            && self.session.state() == State::Idle
            && system::copy(&[&file])
        {
            self.thumbnail = None;
            self.say(&Notice::Copied { file: &file }, None, mtm);
        }
    }

    /// 動画と、代表のコマの画像を、一緒にクリップボードに入れる。
    fn copy_for_agent(&mut self, from_menu: bool, mtm: MainThreadMarker) {
        let Some(clip) = self
            .service
            .last()
            .filter(|_| self.session.state() == State::Idle)
        else {
            return;
        };
        if from_menu {
            self.thumbnail = None;
            self.place = None;
        }
        self.say(&Notice::MakingFrames, self.place, mtm);
        let (service, notice) = (self.service.clone(), self.notice);
        thread::spawn(move || {
            let frames = store::frames(&service, &clip);
            post(Signal::Framed(notice, clip, frames));
        });
    }

    fn framed(&mut self, notice: u64, clip: &PathBuf, frames: &[PathBuf], mtm: MainThreadMarker) {
        // 待つ間に次の録画を始めたら、その動画をクリップボードから追い出さない。
        if notice != self.notice {
            return;
        }
        let files: Vec<_> = std::iter::once(clip)
            .chain(frames)
            .map(PathBuf::as_path)
            .collect();
        system::copy(&files);
        self.say(
            &Notice::ForAgent {
                frames: frames.len(),
            },
            self.place,
            mtm,
        );
    }

    fn save_elsewhere(&mut self) {
        let Some(unsaved) = self.unsaved.clone() else {
            return;
        };
        self.close_notice_if_idle();
        let (service, desktop) = (self.service.clone(), Desktop::new(&self.app));
        thread::spawn(move || {
            let start = desktop.movies().unwrap_or_default();
            let moved = desktop.pick_folder(&start).map(|folder| {
                service
                    .place_in(&unsaved.file, &folder, &unsaved.stem)
                    .map_err(|_| ())
            });
            post(Signal::Moved(moved));
        });
    }

    fn moved(&mut self, moved: Option<Result<PathBuf, ()>>, mtm: MainThreadMarker) {
        let is_idle = self.session.state() == State::Idle;
        match moved {
            Some(Ok(file)) => {
                self.set_unsaved(None);
                if is_idle {
                    system::copy(&[&file]);
                    let folder = file.parent().and_then(|folder| folder.file_name());
                    let folder = folder.unwrap_or_default().to_string_lossy().into_owned();
                    let notice = Notice::Saved {
                        folder: &folder,
                        file: &file,
                        note: None,
                    };
                    self.say(&notice, self.place, mtm);
                }
            }
            Some(Err(())) if is_idle => {
                self.say(
                    &Notice::Unsaved {
                        folder: "選んだフォルダ",
                    },
                    self.place,
                    mtm,
                );
            }
            Some(Err(())) | None => {}
        }
    }

    fn set_unsaved(&mut self, unsaved: Option<Unsaved>) {
        HAS_UNSAVED.store(unsaved.is_some(), Ordering::Relaxed);
        self.unsaved = unsaved;
        self.refresh();
    }

    /// `place` がなければ、メニューバーの下に出す。
    fn say(&mut self, notice: &Notice<'_>, place: Option<(Screen, Rect)>, mtm: MainThreadMarker) {
        self.close_notice();
        let below_menu = || {
            let screen = Screen::all(mtm).into_iter().next()?;
            Some((
                screen,
                Rect::new(screen.area.right(), screen.area.y, 0.0, 0.0),
            ))
        };
        let Some((screen, region)) = place.or_else(below_menu) else {
            return;
        };
        let text = notice.text();
        let message = text.message(self.thumbnail.as_ref().map(Thumbnail::image));
        let content = Content::Message(message);
        self.hud = Some(Hud::show(&screen, region, &content, Rc::new(press), mtm));
        if let Some(seconds) = notice.seconds() {
            post_after(Duration::from_secs(seconds), Signal::Expired(self.notice));
        }
    }

    fn close_notice(&mut self) {
        self.notice += 1;
        self.hud = None;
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
        if self.hud.as_ref().is_some_and(Hud::is_pointed) {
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
        match self.session.state() {
            State::Idle | State::Selecting => self.app.exit(0),
            _ => {
                self.quits = true;
                self.step(Event::Stop, mtm);
            }
        }
    }
}

fn press(press: Press) {
    post(Signal::Press(press));
}
