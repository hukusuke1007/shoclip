//! エージェントからの頼みごと（MCP）。窓口は `crates/shoclip-mcp`、撮るのはここ。
//!
//! 設定でオンにしている間だけ、自分の権限で動くプログラムからの接続を受ける。撮ったものは専用の
//! フォルダに置き、利用者の保存先とクリップボードには入れない。

use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use serde_json::json;
use shoclip_core::geometry::{Rect, Size, still};
use shoclip_core::language::Language;
use shoclip_core::limits::longest;
use shoclip_core::name;
use shoclip_core::places::{Display, part, shown_on};
use shoclip_core::settings::Format;
use shoclip_core::trouble::Trouble;
use shoclip_mac::{permission, still, targets, thumbnail};
use shoclip_mcp::{Answer, Ask, Region, Target, answer};
use shoclip_service::Service;
use shoclip_service::texts::Texts;

use crate::control::{Signal, post};
use crate::notice::reason;
use crate::store::is_image;
use crate::{store, system};

/// 録画を止め忘れても、いつまでも撮り続けない。
const SECONDS: u32 = 120;
/// 撮り始めと書き終わりの返事を待つ長さ。どちらも、撮る側の時間切れより長くする。
const START_LIMIT: Duration = Duration::from_secs(15);
const STOP_LIMIT: Duration = Duration::from_secs(90);

/// 今の受付の番号。変わったら、前の受付は終わる。
static DOOR: AtomicU64 = AtomicU64::new(0);

pub const CLOSED: &str = "The user turned off capturing via MCP in ShoClip.";

/// 受付の場所。`shoclip mcp` は、アプリの窓口を使わずに同じ場所を求める。
pub fn socket() -> PathBuf {
    let config = system::root().map(|root| root.join("config"));
    let config = config.unwrap_or_else(|| {
        let home = std::env::home_dir().unwrap_or_default();
        home.join("Library/Application Support/app.product.shoclip")
    });
    config.join("agent.sock")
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
                    let done = is_open(own).then(|| work(&service, own, ask));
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
    post(Signal::AgentLeaves);
}

/// エージェントが頼んだ録画。止めた後も、受け取りに来るまで覚えておく。
pub struct Take {
    pub limit: Duration,
    begun: Option<Sender<Result<(), String>>>,
    waiting: Option<Sender<Taken>>,
    taken: Option<Taken>,
    is_left: bool,
}

/// 利用者が中断した録画の、代わりの返事。
pub const DROPPED: &str = "The user cancelled this recording, so nothing was saved.";

/// 録画のファイル。撮れなければ、その理由。
pub type Taken = Result<PathBuf, String>;

/// 録画の場所と長さ。
pub struct Wish {
    /// 頼まれた受付の番号
    pub door: u64,
    pub display: u32,
    pub region: Rect,
    pub limit: Duration,
}

impl Take {
    pub fn new(limit: Duration, begun: Sender<Result<(), String>>) -> Self {
        Self {
            limit,
            begun: Some(begun),
            waiting: None,
            taken: None,
            is_left: false,
        }
    }

    pub fn is_going(&self) -> bool {
        self.taken.is_none()
    }

    /// 撮っている間に受付をやめた。撮れたものは、誰にも渡さずに捨てる。
    pub fn leave(&mut self) {
        self.is_left = true;
    }

    pub fn is_left(&self) -> bool {
        self.is_left
    }

    pub fn begin(&mut self) {
        if let Some(begun) = self.begun.take() {
            let _ = begun.send(Ok(()));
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

fn work(service: &Service, door: u64, ask: Ask) -> Answer {
    if !permission::is_allowed() {
        return Answer::refusal(
            "ShoClip doesn’t have the Screen Recording permission. Ask the user to allow ShoClip in \
             System Settings > Privacy & Security > Screen & System Audio Recording.",
        );
    }
    let done = match ask {
        Ask::List => list(),
        Ask::Shoot { target } => {
            // 撮られたことが分かるように、メニューバーのカニを動かす。
            post(Signal::AgentShoots(true));
            let shot = shoot(service, target);
            post(Signal::AgentShoots(false));
            shot
        }
        Ask::Start { target, seconds } => start(door, target, seconds),
        Ask::Stop => stop(service, door),
        Ask::Last => last(service),
    };
    done.unwrap_or_else(Answer::refusal)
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
    let windows: Vec<_> = windows
        .iter()
        .map(|one| {
            let Rect { width, height, .. } = one.place;
            json!({"id": one.id, "app": one.app, "title": one.title, "width": width, "height": height})
        })
        .collect();
    Ok(Answer {
        text: json!({"displays": displays, "windows": windows}).to_string(),
        ..Answer::default()
    })
}

/// 主な画面の左上が、座標の原点になる。
fn main_of(displays: &[Display]) -> Option<&Display> {
    let at_origin = |one: &&Display| one.place.x == 0.0 && one.place.y == 0.0;
    displays.iter().find(at_origin).or(displays.first())
}

const NO_WINDOW: &str = "There’s no open window with that ID. Call list_targets again.";
const NO_DISPLAY: &str = "There’s no display with that ID. Call list_targets again.";
const NO_REGION: &str = "The region is outside the target, or smaller than 16 points on a side.";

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

fn shoot(service: &Service, target: Target) -> Result<Answer, String> {
    service.files().sweep();
    let stem = name::stem(jiff::ZonedDateTime::now().datetime());
    let file = service.files().fresh_frame(&stem, "png");
    let shot = if let Some(id) = target.window {
        let (_, windows) = targets::all().map_err(|error| why(&error))?;
        let window = windows.iter().find(|one| one.id == id).ok_or(NO_WINDOW)?;
        let region = target
            .region
            .map(|region| cut(Some(region), size(window.place)))
            .transpose()?;
        still::take_window(id, region, &file)
    } else {
        let (display, region) = on_display(target)?;
        let scale = still::scale(display).map_err(|error| why(&error))?;
        still::take(display, still(region, scale), &file).map(|_| ())
    };
    shot.map_err(|error| why(&error))?;
    show(service, &file, &file)
}

/// 縮めた画像を見せ、`file` の場所を教える。
fn show(service: &Service, image: &Path, file: &Path) -> Result<Answer, String> {
    let stem = image.file_stem().unwrap_or_default().to_string_lossy();
    let preview = service
        .files()
        .fresh_frame(&format!("{stem} preview"), "png");
    if !thumbnail::preview(image, &preview) {
        return Err(why(&Trouble::NotWritten));
    }
    Ok(Answer {
        text: json!({"file": file}).to_string(),
        images: vec![preview],
        is_error: false,
    })
}

fn start(door: u64, target: Target, seconds: Option<u32>) -> Result<Answer, String> {
    let (display, region) = on_display(target)?;
    let limit = Duration::from_secs(u64::from(seconds.unwrap_or(SECONDS).max(1)));
    let limit = limit.min(longest(Format::Mp4));
    let (begun, answer) = channel();
    let wish = Wish {
        door,
        display,
        region,
        limit,
    };
    post(Signal::AgentRecords(wish, begun));
    hear(&answer, START_LIMIT)??;
    let seconds = limit.as_secs();
    Ok(Answer {
        text: format!(
            "Recording. It stops by itself after {seconds} seconds. Call stop_recording to get the result."
        ),
        ..Answer::default()
    })
}

fn stop(service: &Service, door: u64) -> Result<Answer, String> {
    let (done, answer) = channel();
    post(Signal::AgentStops(door, done));
    let file = hear(&answer, STOP_LIMIT)??;
    Ok(play(service, &file))
}

/// 動画を、変わった所のコマを並べた画像で見せる。
fn play(service: &Service, file: &Path) -> Answer {
    Answer {
        text: json!({"file": file}).to_string(),
        images: store::frames(service, file),
        is_error: false,
    }
}

fn last(service: &Service) -> Result<Answer, String> {
    let file = service
        .look()
        .ok_or("The user hasn’t captured anything yet, or the file was moved or deleted.")?;
    if is_image(&file) {
        show(service, &file, &file)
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
    fn a_take_is_kept_until_someone_asks() {
        let (begun, started) = channel();
        let mut take = Take::new(Duration::from_secs(1), begun);
        take.begin();
        assert_eq!(started.recv(), Ok(Ok(())));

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
        let mut take = Take::new(Duration::from_secs(1), begun);
        let (done, taken) = channel();
        take.wait(done);
        take.end(Err("no".into()));

        assert_eq!(started.recv(), Ok(Err("no".into())));
        assert_eq!(taken.recv(), Ok(Err("no".into())));
    }
}
