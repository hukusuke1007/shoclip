//! エージェントとコマンドからの頼みごと。窓口は `crates/shoclip-mcp` と `crates/shoclip-cli`、撮るのはここ。
//!
//! 設定でオンにしている間だけ、自分の権限で動くプログラムからの接続を受ける。撮ったものは専用の
//! フォルダに置き、利用者の保存先とクリップボードには入れない。

use std::fs::{self, Permissions};
use std::io;
use std::net::Shutdown;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use shoclip_core::geometry::{Rect, Size, still};
use shoclip_core::language::Language;
use shoclip_core::limits::AGENT_LONGEST;
use shoclip_core::name;
use shoclip_core::places::{Display, Window, find, is_hidden, part, shown_on};
use shoclip_core::session::{Event, Id};
use shoclip_core::trouble::Trouble;
use shoclip_mcp::{Answer, Ask, Region, Target, answer, hears_stop, say};
use shoclip_service::Service;
use shoclip_service::texts::Texts;

use crate::control::{Signal, post};
use crate::notice::reason;
use crate::os::{self, permission, still, targets, thumbnail};
use crate::store::is_image;
use crate::{store, system};

/// 録画を止め忘れても、いつまでも撮り続けない。
const SECONDS: u32 = 120;
/// 撮り始めの返事を待つ長さ。撮る側の時間切れより長くする。
const START_LIMIT: Duration = Duration::from_secs(15);
/// 録画の結果を、1回の頼みごとで待つ長さ。Codex など、60秒答えないと失敗とみなすものがある。
const STOP_LIMIT: Duration = Duration::from_secs(45);

/// 今の受付の番号。変わったら、前の受付は終わる。
static DOOR: AtomicU64 = AtomicU64::new(0);
/// コマンドの録画に付けた番号の、最後のもの。
static COMMANDS: AtomicU64 = AtomicU64::new(0);

pub const CLOSED: &str = "The user turned off capturing via MCP and commands in ShoClip.";

/// 受付の場所。`shoclip` コマンドは、アプリの窓口を使わずに同じ場所を求める。
pub fn socket() -> PathBuf {
    let config = system::root().map(|root| root.join("config"));
    config
        .unwrap_or_else(os::desktop::config)
        .join("agent.sock")
}

/// 受付を始める。
pub fn open(service: Arc<Service>) -> io::Result<()> {
    close();
    let socket = socket();
    let listener = UnixListener::bind(&socket)?;
    fs::set_permissions(&socket, Permissions::from_mode(0o600))?;
    let own = DOOR.load(Ordering::SeqCst);
    thread::spawn(move || {
        for stream in listener.incoming() {
            if !is_open(own) {
                return;
            }
            let Ok(stream) = stream else { continue };
            let service = service.clone();
            thread::spawn(move || {
                answer(&stream, |ask| {
                    // つないだまま待っていた頼みごとや、撮っている間にやめた受付には、何も渡さない。
                    let done = is_open(own).then(|| work(&service, own, ask, &stream));
                    done.filter(|_| is_open(own))
                        .unwrap_or_else(|| Answer::refusal(CLOSED))
                })
            });
        }
    });
    Ok(())
}

/// 録画は、始める直前にメインスレッドでも確かめる。`close` は番号を変えてから `AgentLeaves` を送るので、
/// ここを通った録画は、必ずその後の `AgentLeaves` で止まる。
pub fn is_open(own: u64) -> bool {
    DOOR.load(Ordering::SeqCst) == own
}

/// 受付をやめ、エージェントが頼んだ録画も止める。
pub fn close() {
    DOOR.fetch_add(1, Ordering::SeqCst);
    let socket = socket();
    // 待っている受付を起こして、番号が変わったことに気づかせる。
    let _ = UnixStream::connect(&socket);
    let _ = fs::remove_file(&socket);
    post(Signal::AgentLeaves(None));
}

/// 録画を頼んだ相手。止めるのも受け取るのも、この相手だけができる。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Owner {
    /// MCP の窓口のプロセス。前の版の窓口は、番号を言わない
    Agent(Option<u32>),
    /// `shoclip record` の1回ごとの番号
    Command(u64),
}

/// エージェントかコマンドが頼んだ録画。エージェントのものは、止めた後も、受け取りに来るまで覚えておく。
pub struct Take {
    pub owner: Owner,
    pub limit: Duration,
    is_timed: bool,
    begun: Option<Sender<Result<Id, String>>>,
    waiting: Option<Sender<Taken>>,
    taken: Option<Taken>,
    is_left: bool,
}

/// 利用者が中断した録画の、代わりの返事。
pub const DROPPED: &str = "The user cancelled this recording, so nothing was saved.";
const UNFINISHED: &str = "The recording isn’t finished yet. Call stop_recording again to keep waiting for the \
                          result, or pass now: true to end the recording right away.";

/// 録画のファイル。撮れなければ、その理由。
pub type Taken = Result<PathBuf, String>;

/// 録画の場所と長さ。
pub struct Wish {
    pub owner: Owner,
    /// 頼まれた受付の番号
    pub door: u64,
    pub display: u32,
    pub region: Rect,
    pub limit: Duration,
    /// 長さを頼まれたか。頼まれたら、結果を聞かれても、そこまで撮る
    pub is_timed: bool,
    /// 始まったら、その番号を送る。始められなければ、その理由を送る
    pub begun: Sender<Result<Id, String>>,
    /// 撮り終えたら送る。なければ、受け取りに来るまで覚えておく
    pub done: Option<Sender<Taken>>,
}

impl Take {
    pub fn new(wish: Wish) -> Self {
        Self {
            owner: wish.owner,
            limit: wish.limit,
            is_timed: wish.is_timed,
            begun: Some(wish.begun),
            waiting: wish.done,
            taken: None,
            is_left: false,
        }
    }

    pub fn is_going(&self) -> bool {
        self.taken.is_none()
    }

    /// 結果を聞かれたら、撮っている途中でも止めるか。
    pub fn stops(&self, now: bool) -> bool {
        self.is_going() && (now || !self.is_timed)
    }

    /// 撮っている間に、受付をやめたか、相手がいなくなった。撮れたものは、誰にも渡さずに捨てる。
    pub fn leave(&mut self) {
        self.is_left = true;
    }

    pub fn is_left(&self) -> bool {
        self.is_left
    }

    pub fn begin(&mut self, id: Id) {
        if let Some(begun) = self.begun.take() {
            let _ = begun.send(Ok(id));
        }
    }

    pub fn end(&mut self, taken: Taken) {
        if let (Some(begun), Err(why)) = (self.begun.take(), &taken) {
            let _ = begun.send(Err(why.clone()));
        }
        if let Some(waiting) = self.waiting.take() {
            let _ = waiting.send(taken.clone());
        }
        self.taken = Some(taken);
    }

    pub fn wait(&mut self, waiting: Sender<Taken>) {
        match &self.taken {
            Some(taken) => {
                let _ = waiting.send(taken.clone());
            }
            None => self.waiting = Some(waiting),
        }
    }
}

/// エージェントに見せる理由。いつも英語にする。
pub fn why(trouble: &Trouble) -> String {
    reason(trouble, Texts::of(Language::En)).to_owned()
}

fn work(service: &Service, door: u64, ask: Ask, stream: &UnixStream) -> Answer {
    // 撮らないので、許可がなくても答える。
    if ask == Ask::Folders {
        return Answer::new(service.folders());
    }
    if !permission::is_allowed() {
        return Answer::refusal(os::desktop::NO_PERMISSION);
    }
    if !os::SEES_WINDOWS && wants_window(&ask) {
        return Answer::refusal(NO_WINDOWS);
    }
    let done = match ask {
        Ask::List | Ask::Folders => list(),
        Ask::Find { name, host } => look_for(&name, host.as_deref()),
        Ask::Shoot { target, only_file } => {
            // 撮られたことが分かるように、メニューバーのカニを動かす。
            post(Signal::Shoots(true));
            thread::sleep(os::SETTLE);
            let shot = shoot(service, target, only_file);
            post(Signal::Shoots(false));
            shot
        }
        Ask::Start {
            target,
            seconds,
            by,
        } => start(Owner::Agent(by), door, target, seconds),
        Ask::Stop { by, now } => stop(service, Owner::Agent(by), door, now),
        Ask::Record { target } => record(door, target, stream),
        Ask::Last { only_file } => last(service, only_file),
    };
    done.unwrap_or_else(Answer::refusal)
}

const fn wants_window(ask: &Ask) -> bool {
    match ask {
        Ask::Find { .. } => true,
        Ask::Shoot { target, .. } | Ask::Start { target, .. } | Ask::Record { target } => {
            target.window.is_some()
        }
        Ask::List | Ask::Folders | Ask::Stop { .. } | Ask::Last { .. } => false,
    }
}

fn list() -> Result<Answer, String> {
    let (displays, windows) = targets::all().map_err(|error| why(&error))?;
    let main = main_of(&displays).map(|display| display.id);
    let displays: Vec<_> = displays
        .iter()
        .map(|one| {
            let Rect { width, height, .. } = one.place;
            json!({"id": one.id, "is_main": Some(one.id) == main, "width": width, "height": height})
        })
        .collect();
    let windows: Vec<_> = windows.iter().map(described).collect();
    Ok(Answer::new(
        json!({"displays": displays, "windows": windows}),
    ))
}

fn described(window: &Window) -> Value {
    let Rect { width, height, .. } = window.place;
    json!({"id": window.id, "app": window.app, "title": window.title, "width": width, "height": height})
}

fn look_for(name: &str, host: Option<&str>) -> Result<Answer, String> {
    let (_, windows) = targets::all().map_err(|error| why(&error))?;
    let found = find(&windows, name, host);
    let found: Vec<_> = found.into_iter().map(described).collect();
    Ok(Answer::new(json!({ "windows": found })))
}

/// 主な画面の左上が、座標の原点になる。
fn main_of(displays: &[Display]) -> Option<&Display> {
    let at_origin = |one: &&Display| one.place.x == 0.0 && one.place.y == 0.0;
    displays.iter().find(at_origin).or(displays.first())
}

const NO_WINDOWS: &str = "ShoClip can’t capture a single window on Linux. Capture a display, or pass a \
                          region of it.";
const NO_WINDOW: &str = "There’s no open window with that ID. List the windows again.";
const NO_DISPLAY: &str = "There’s no display with that ID. List the displays again.";
const NO_REGION: &str = "The region is outside the target, or smaller than 16 points on a side.";
const HIDDEN: &str = "This window is completely hidden behind other windows. Many apps stop drawing then, so \
                      the image may be blank or out of date. If it looks wrong, make at least a part of the \
                      window visible and take it again.";

fn cut(region: Option<Region>, size: Size) -> Result<Rect, String> {
    let region = region.map_or(
        Rect::new(0.0, 0.0, size.width, size.height),
        |Region {
             x,
             y,
             width,
             height,
         }| Rect::new(x, y, width, height),
    );
    part(region, size).ok_or_else(|| NO_REGION.into())
}

const fn size(place: Rect) -> Size {
    Size {
        width: place.width,
        height: place.height,
    }
}

/// 画面の番号と、その画面の中での範囲。窓なら、今見えている所。
fn on_display(target: Target) -> Result<(u32, Rect), String> {
    let (displays, windows) = targets::all().map_err(|error| why(&error))?;
    if let Some(id) = target.window {
        let window = windows.iter().find(|one| one.id == id).ok_or(NO_WINDOW)?;
        let inside = cut(target.region, size(window.place))?;
        let (x, y) = (window.place.x + inside.x, window.place.y + inside.y);
        let region = Rect { x, y, ..inside };
        return shown_on(region, &displays).ok_or_else(|| NO_REGION.into());
    }
    let display = match target.display {
        Some(id) => displays.iter().find(|one| one.id == id),
        None => main_of(&displays),
    };
    let display = display.ok_or(NO_DISPLAY)?;
    Ok((display.id, cut(target.region, size(display.place))?))
}

fn shoot(service: &Service, target: Target, only_file: bool) -> Result<Answer, String> {
    service.files().sweep();
    let stem = name::stem(jiff::ZonedDateTime::now().datetime());
    let file = service.files().fresh_frame(&stem, "png");
    let mut is_covered = false;
    let shot = if let Some(id) = target.window {
        let (displays, windows) = targets::all().map_err(|error| why(&error))?;
        let window = windows.iter().find(|one| one.id == id).ok_or(NO_WINDOW)?;
        let region = target
            .region
            .map(|region| cut(Some(region), size(window.place)))
            .transpose()?;
        is_covered = is_hidden(window.place, &targets::covers(id), &displays);
        still::take_window(id, region, &file)
    } else {
        let (display, region) = on_display(target)?;
        let scale = still::scale(display).map_err(|error| why(&error))?;
        still::take(display, still(region, scale), &file).map(|_| ())
    };
    shot.map_err(|error| why(&error))?;
    let mut answer = if only_file {
        place_of(&file)
    } else {
        show(service, &file)?
    };
    if is_covered {
        answer.text = json!({ "file": file, "note": HIDDEN }).to_string();
    }
    Ok(answer)
}

/// ファイルの場所だけの答え。
fn place_of(file: &Path) -> Answer {
    Answer::new(json!({ "file": file }))
}

/// 縮めた画像も見せる。
fn show(service: &Service, file: &Path) -> Result<Answer, String> {
    let stem = file.file_stem().unwrap_or_default().to_string_lossy();
    let preview = service
        .files()
        .fresh_frame(&format!("{stem} preview"), "png");
    if !thumbnail::preview(file, &preview) {
        return Err(why(&Trouble::NotWritten));
    }
    Ok(Answer {
        images: vec![preview],
        ..place_of(file)
    })
}

/// 録画を頼み、最初の1枚が撮れるまで待つ。`done` には、撮り終えたものが届く。
fn begin(
    (owner, door): (Owner, u64),
    target: Target,
    (limit, is_timed): (Duration, bool),
    done: Option<Sender<Taken>>,
) -> Result<Id, String> {
    let (display, region) = on_display(target)?;
    let (begun, answer) = channel();
    let wish = Wish {
        owner,
        door,
        display,
        region,
        limit,
        is_timed,
        begun,
        done,
    };
    post(Signal::AgentRecords(wish));
    // この後で始まっても、頼んだ相手は知らない。
    hear(&answer, START_LIMIT).inspect_err(|_| post(Signal::AgentLeaves(Some(owner))))?
}

fn start(owner: Owner, door: u64, target: Target, seconds: Option<u32>) -> Result<Answer, String> {
    let limit = Duration::from_secs(u64::from(seconds.unwrap_or(SECONDS).max(1)));
    let limit = limit.min(AGENT_LONGEST);
    let is_timed = seconds.is_some();
    begin((owner, door), target, (limit, is_timed), None)?;
    let seconds = limit.as_secs();
    Ok(Answer::new(if is_timed {
        format!(
            "Recording for {seconds} seconds. Call stop_recording to get the result. It waits until the \
             recording ends. To end it sooner, pass now: true."
        )
    } else {
        format!(
            "Recording. Call stop_recording to stop it and get the result. It stops by itself after \
             {seconds} seconds."
        )
    }))
}

fn stop(service: &Service, owner: Owner, door: u64, now: bool) -> Result<Answer, String> {
    let (done, answer) = channel();
    post(Signal::AgentStops {
        door,
        owner,
        now,
        done,
    });
    // 待つのをやめても、撮れたものは、次に聞かれるまで残る。
    answer.recv_timeout(STOP_LIMIT).map_or_else(
        |_| Ok(Answer::new(UNFINISHED)),
        |taken| Ok(play(service, &taken?)),
    )
}

/// 相手がつないでいる間だけ録画する。止めるように言わずに切ったら、強制終了したとみなして捨てる。
fn record(door: u64, target: Target, stream: &UnixStream) -> Result<Answer, String> {
    let owner = Owner::Command(COMMANDS.fetch_add(1, Ordering::Relaxed));
    let (done, taken) = channel();
    let id = begin((owner, door), target, (AGENT_LONGEST, false), Some(done))?;
    // 相手がもう切っていたら、次に読むときに分かる。
    let _ = say(stream, &Answer::new("Recording."));
    let taken = thread::scope(|scope| {
        scope.spawn(|| {
            post(if hears_stop(stream) {
                Signal::Session(Event::Stop(id))
            } else {
                Signal::AgentLeaves(Some(owner))
            });
        });
        let taken = taken.recv();
        // 上限や停止ボタンで先に終わったら、まだ相手の言うことを待っている。
        let _ = stream.shutdown(Shutdown::Read);
        taken
    });
    let file = taken.unwrap_or_else(|_| Err(DROPPED.into()))?;
    Ok(place_of(&file))
}

/// 動画を、変わった所のコマを並べた画像で見せる。
fn play(service: &Service, file: &Path) -> Answer {
    Answer {
        images: store::frames(service, file),
        ..place_of(file)
    }
}

fn last(service: &Service, only_file: bool) -> Result<Answer, String> {
    let file = service
        .look()
        .ok_or("The user hasn’t captured anything yet, or the file was moved or deleted.")?;
    if only_file {
        Ok(place_of(&file))
    } else if is_image(&file) {
        show(service, &file)
    } else {
        Ok(play(service, &file))
    }
}

fn hear<T>(answer: &Receiver<T>, limit: Duration) -> Result<T, String> {
    answer
        .recv_timeout(limit)
        .map_err(|_| "ShoClip didn’t answer in time.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_take_with_a_requested_length_stops_early_only_when_told_to() {
        let (begun, _started) = channel();
        let mut take = take(begun, None);
        assert!(take.stops(false));

        take.is_timed = true;
        assert!(!take.stops(false));
        assert!(take.stops(true));

        take.end(Ok("a.mp4".into()));
        assert!(!take.stops(true));
    }

    fn take(begun: Sender<Result<Id, String>>, done: Option<Sender<Taken>>) -> Take {
        Take::new(Wish {
            owner: Owner::Agent(None),
            door: 0,
            display: 1,
            region: Rect::new(0.0, 0.0, 100.0, 100.0),
            limit: Duration::from_secs(1),
            is_timed: false,
            begun,
            done,
        })
    }

    #[test]
    fn a_take_is_kept_until_someone_asks() {
        let (begun, started) = channel();
        let mut take = take(begun, None);
        take.begin(7);
        assert_eq!(started.recv(), Ok(Ok(7)));

        // 利用者が先に止めても、後から受け取れる。
        take.end(Ok("a.mp4".into()));
        assert!(!take.is_going());
        let (done, taken) = channel();
        take.wait(done);
        assert_eq!(taken.recv(), Ok(Ok("a.mp4".into())));
    }

    #[test]
    fn a_take_that_never_began_says_why() {
        let (begun, started) = channel();
        let (done, taken) = channel();
        take(begun, Some(done)).end(Err("no".into()));

        assert_eq!(started.recv(), Ok(Err("no".into())));
        assert_eq!(taken.recv(), Ok(Err("no".into())));
    }
}
