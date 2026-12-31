//! `shoclip` コマンドを、偽の ShoClip につないで動かす。画面は撮らない。

use std::fs;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use shoclip_core::geometry::Rect;
use shoclip_core::places::{Window, find};
use shoclip_mcp::{Answer, Ask, answer, hears_stop, say};
use tempfile::TempDir;

/// 録画の間、偽の ShoClip が見るファイル。コマンドが作ると、そのことが起きる。
const OPENED: &str = "opened";
const STOPPED: &str = "stopped";
const CANCELLED: &str = "cancelled";

/// ほかの窓に隠れている窓。
const HIDDEN: u32 = 12;

/// 偽の ShoClip と、その間に起きたこと。
struct Fake {
    root: TempDir,
    log: Receiver<String>,
}

#[derive(Clone)]
struct Clerk {
    root: PathBuf,
    log: Sender<String>,
}

fn window(id: u32, app: &str, title: &str) -> Window {
    Window {
        id,
        app: app.into(),
        bundle: format!("com.example.{app}"),
        title: title.into(),
        place: Rect::new(0.0, 0.0, 800.0, 600.0),
    }
}

impl Clerk {
    fn has(&self, name: &str) -> bool {
        self.root.join(name).exists()
    }

    fn windows(&self) -> Vec<Window> {
        let mut windows = vec![
            window(10, "Notes", "買い物\tメモ"),
            window(11, "Browser", "A"),
            window(HIDDEN, "Browser", "B"),
            window(13, "Terminal", "shoclip record --window Late"),
        ];
        if self.has(OPENED) {
            windows.push(window(14, "Late", ""));
        }
        windows
    }

    fn captured(&self, name: &str) -> Answer {
        let file = self.root.join(name);
        fs::write(&file, name).unwrap();
        Answer::new(json!({ "file": file }))
    }

    fn work(&self, ask: Ask, stream: &UnixStream) -> Answer {
        let shown = |one: &Window| {
            json!({"id": one.id, "app": one.app, "title": one.title,
                   "width": one.place.width, "height": one.place.height})
        };
        match ask {
            Ask::List => {
                let windows: Vec<_> = self.windows().iter().map(shown).collect();
                let display = json!({"id": 1, "is_main": true, "width": 1512.0, "height": 982.5});
                Answer::new(json!({"displays": [display], "windows": windows}))
            }
            Ask::Find { name, host } => {
                let windows = self.windows();
                let found = find(&windows, &name, host.as_deref());
                let found: Vec<_> = found.into_iter().map(shown).collect();
                Answer::new(json!({ "windows": found }))
            }
            Ask::Shoot { target, only_file } => {
                assert!(only_file);
                self.log.send(format!("shoot {:?}", target.window)).unwrap();
                let shot = self.captured("shot.png");
                if target.window != Some(HIDDEN) {
                    return shot;
                }
                let file = self.root.join("shot.png");
                Answer::new(json!({"file": file, "note": "It may be blank."}))
            }
            Ask::Record { target } if target.display == Some(9) => {
                Answer::refusal("ShoClip is busy with another capture.")
            }
            Ask::Record { target } => {
                self.log
                    .send(format!("record {:?}", target.window))
                    .unwrap();
                say(stream, &Answer::new("Recording.")).unwrap();
                self.film(stream)
            }
            Ask::Last { only_file } => Answer {
                images: if only_file {
                    Vec::new()
                } else {
                    vec!["/a/1.png".into(), "/a/2.png".into()]
                },
                ..self.captured("last.mp4")
            },
            Ask::Folders => Answer::new(json!({
                "images": {"path": "/Users/me/Desktop", "exists": true},
                "videos": {"path": "/Volumes/外付け/動画", "exists": false},
                "captures": {"path": "/cache/frames", "kept_days": 7},
            })),
            Ask::Start { .. } | Ask::Stop { .. } => Answer::refusal("no"),
        }
    }

    fn film(&self, stream: &UnixStream) -> Answer {
        let (ends, ended) = channel();
        let own = stream.try_clone().unwrap();
        thread::spawn(move || ends.send(hears_stop(&own)));
        loop {
            if let Ok(is_asked) = ended.recv_timeout(Duration::from_millis(20)) {
                let how = if is_asked { "saved" } else { "dropped" };
                self.log.send(how.into()).unwrap();
                return self.captured("clip.mp4");
            }
            if self.has(STOPPED) {
                return self.captured("clip.mp4");
            }
            if self.has(CANCELLED) {
                return Answer::refusal("The user cancelled this recording.");
            }
        }
    }
}

impl Fake {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let listener = UnixListener::bind(root.path().join("a.sock")).unwrap();
        let (sender, log) = channel();
        let clerk = Clerk {
            root: root.path().into(),
            log: sender,
        };
        thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let clerk = clerk.clone();
                thread::spawn(move || answer(&stream, |ask| clerk.work(ask, &stream)));
            }
        });
        Self { root, log }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    fn shoclip(&self, args: &[&str]) -> Command {
        let mut command = shoclip(self.root.path(), args);
        command.env("__CFBundleIdentifier", "com.example.Terminal");
        command
    }

    fn run(&self, args: &[&str]) -> Done {
        Done::from(self.shoclip(args).output().unwrap())
    }

    /// `script` を動かしている間、録画する。
    fn record(&self, options: &[&str], script: &str) -> Done {
        self.run(&[&["record"], options, &["--", "sh", "-c", script]].concat())
    }

    fn next(&self) -> String {
        self.log.recv_timeout(Duration::from_secs(5)).unwrap()
    }

    /// 起きたことを、もう残っていないか。
    fn is_quiet(&self) -> bool {
        self.log.try_recv().is_err()
    }

    /// 録画しながら `script` を動かし、始まるまで待つ。端末の Ctrl+C とは別に扱うよう、グループを分ける。
    fn start(&self, script: &str) -> Child {
        let child = self
            .shoclip(&["record", "--", "sh", "-c", script])
            .process_group(0)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        assert_eq!(self.next(), "record None");
        let begun = Instant::now();
        while !self.path("ready").exists() {
            assert!(begun.elapsed() < Duration::from_secs(5));
            thread::sleep(Duration::from_millis(10));
        }
        child
    }
}

fn shoclip(root: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_shoclip-cli"));
    command
        .args(args)
        .current_dir(root)
        .env("SHOCLIP_SOCKET", root.join("a.sock"));
    command
}

fn kill(signal: &str, child: &Child) {
    let pid = child.id().to_string();
    let killed = Command::new("kill").args([signal, &pid]).status().unwrap();
    assert!(killed.success());
}

#[derive(Debug)]
struct Done {
    code: Option<i32>,
    out: String,
    err: String,
}

impl From<Output> for Done {
    fn from(output: Output) -> Self {
        Self {
            code: output.status.code(),
            out: String::from_utf8(output.stdout).unwrap(),
            err: String::from_utf8(output.stderr).unwrap(),
        }
    }
}

impl Done {
    #[track_caller]
    fn is(&self, code: i32, out: &str) {
        assert_eq!(
            (self.code, self.out.as_str()),
            (Some(code), out),
            "{self:?}"
        );
    }

    #[track_caller]
    fn says(&self, text: &str) {
        assert!(self.err.contains(text), "{self:?}");
    }
}

#[test]
fn results_can_be_passed_to_other_commands() {
    let fake = Fake::new();
    let shot = fake.run(&["shot", "--window", "notes"]);
    shot.is(0, &format!("{}\n", fake.path("shot.png").display()));
    assert_eq!(shot.err, "");
    assert_eq!(fake.next(), "shoot Some(10)");

    let last = format!("{}\n", fake.path("last.mp4").display());
    fake.run(&["last"]).is(0, &last);
    fake.run(&["last", "--frames"])
        .is(0, "/a/1.png\n/a/2.png\n");
    fake.run(&["folders"]).is(
        0,
        "images\t/Users/me/Desktop\n\
         videos\t/Volumes/外付け/動画\tnot found\n\
         captures\t/cache/frames\tdeleted after 7 days\n",
    );
    fake.run(&["list"]).is(
        0,
        "display\t1\t1512x982.5\tmain\n\
         window\t10\t800x600\tNotes\t買い物 メモ\n\
         window\t11\t800x600\tBrowser\tA\n\
         window\t12\t800x600\tBrowser\tB\n\
         window\t13\t800x600\tTerminal\tshoclip record --window Late\n",
    );
    for (name, key) in [("list", "windows"), ("folders", "captures")] {
        let json = fake.run(&[name, "--json"]);
        let read: Value = serde_json::from_str(&json.out).unwrap();
        assert!(read[key].is_array() || read[key].is_object(), "{json:?}");
    }
}

#[test]
fn a_shot_is_also_saved_where_it_was_asked_for() {
    let fake = Fake::new();
    fs::create_dir(fake.path("out")).unwrap();
    fs::write(fake.path("out/a.PNG"), "前からある").unwrap();
    let file = fake.path("out/a.PNG");
    let file = file.canonicalize().unwrap();
    let shot = fake.run(&["shot", "-o", "out/a.PNG"]);
    assert_eq!(shot.code, Some(0), "{shot:?}");
    assert_eq!(Path::new(shot.out.trim_end()).canonicalize().unwrap(), file);
    assert_eq!(fs::read_to_string(file).unwrap(), "shot.png");
    assert!(fake.path("shot.png").exists());
    assert_eq!(fake.next(), "shoot None");

    for strange in ["a.jpg", "a", "none/a.png"] {
        fake.run(&["shot", "-o", strange]).is(2, "");
    }
    fake.record(&["-o", "a.gif"], "touch ran").is(2, "");
    assert!(fake.is_quiet() && !fake.path("ran").exists());
}

#[test]
fn a_note_about_the_image_does_not_mix_with_its_path() {
    let fake = Fake::new();
    let shot = fake.run(&["shot", "--window", &HIDDEN.to_string()]);
    shot.is(0, &format!("{}\n", fake.path("shot.png").display()));
    shot.says("shoclip: It may be blank.");
}

#[test]
fn a_name_that_matches_two_windows_captures_nothing() {
    let fake = Fake::new();
    for done in [
        fake.run(&["shot", "--window", "browser"]),
        fake.record(&["--window", "browser"], "touch ran"),
    ] {
        done.is(1, "");
        done.says("\n  11\tBrowser\tA\n  12\tBrowser\tB");
    }
    let shot = fake.run(&["shot", "--window", "nothing"]);
    shot.is(1, "");
    shot.says("shoclip list");
    assert!(fake.is_quiet() && !fake.path("ran").exists());
}

#[test]
fn recording_keeps_the_exit_code_and_the_output_of_the_command() {
    let fake = Fake::new();
    for code in [0, 3] {
        let script = format!("echo out; exit {code}");
        let done = fake.record(&["-o", "after.mp4"], &script);
        done.is(code, "out\n");
        done.says("after.mp4");
        assert_eq!(
            (fake.next(), fake.next()),
            ("record None".into(), "saved".into())
        );
        assert_eq!(
            fs::read_to_string(fake.path("after.mp4")).unwrap(),
            "clip.mp4"
        );
        fs::remove_file(fake.path("after.mp4")).unwrap();
    }

    // 撮れても、置けなければ失敗にする。
    let lost = fake.record(&["-o", "after.mp4"], "mkdir after.mp4");
    lost.is(1, "");
    lost.says("clip.mp4");
}

#[test]
fn a_window_that_opens_later_is_recorded() {
    let fake = Fake::new();
    let done = fake.record(&["--window", "late"], &format!("touch {OPENED}; sleep 1.5"));
    done.is(0, "");
    done.says("Saved the recording to");
    assert_eq!(
        (fake.next(), fake.next()),
        ("record Some(14)".into(), "saved".into())
    );
}

#[test]
fn a_window_that_never_opens_is_reported_after_the_command() {
    let fake = Fake::new();
    let done = fake.record(&["--window", "late"], "sleep 0.6; echo out");
    done.is(1, "out\n");
    done.says("nothing was recorded");
    fake.record(&["--window", "late"], "exit 3").is(3, "");
    assert!(fake.is_quiet());
}

#[test]
fn a_command_does_not_start_when_recording_cannot() {
    let fake = Fake::new();
    let done = fake.record(&["--display", "9"], "touch ran");
    done.is(1, "");
    done.says("busy");
    assert!(!fake.path("ran").exists());

    let missing = fake.run(&["record", "--", "/no/such/command"]);
    missing.is(127, "");
    assert_eq!(
        (fake.next(), fake.next()),
        ("record None".into(), "dropped".into())
    );
}

#[test]
fn the_command_goes_on_when_the_user_ends_the_recording() {
    let fake = Fake::new();
    let stopped = fake.record(&[], &format!("touch {STOPPED}; sleep 0.5; echo out"));
    stopped.is(0, "out\n");
    stopped.says("before the command did");
    stopped.says("clip.mp4");
    fs::remove_file(fake.path(STOPPED)).unwrap();

    let cancelled = fake.record(&[], &format!("touch {CANCELLED}; sleep 0.5; echo out"));
    cancelled.is(1, "out\n");
    cancelled.says("cancelled");
}

#[test]
fn a_signal_ends_the_command_and_keeps_the_recording() {
    for (signal, code) in [("-INT", 130), ("-TERM", 143)] {
        let fake = Fake::new();
        let child = fake.start("touch ready; exec sleep 20");
        kill(signal, &child);
        let done = Done::from(child.wait_with_output().unwrap());
        done.is(code, "");
        done.says("Saved the recording to");
        assert_eq!(fake.next(), "saved");
    }
}

#[test]
fn a_recording_is_dropped_when_shoclip_is_killed() {
    let fake = Fake::new();
    let mut child = fake.start("touch ready; exec sleep 1");
    kill("-KILL", &child);
    child.wait().unwrap();
    assert_eq!(fake.next(), "dropped");
}

#[test]
fn mistakes_and_a_missing_app_are_explained() {
    let root = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| Done::from(shoclip(root.path(), args).output().unwrap());
    let closed = run(&["shot"]);
    closed.is(1, "");
    closed.says("open -a ShoClip");

    let help = run(&[]);
    help.is(2, "");
    help.says("Usage: shoclip");
    for strange in [
        &["shoot"][..],
        &["shot", "--windw", "1"],
        &["shot", "--window", "1", "--display", "1"],
        &["shot", "--region", "1,2"],
        &["record"],
        &["record", "ls"],
    ] {
        run(strange).is(2, "");
    }
    assert_eq!(run(&["--help"]).code, Some(0));
    run(&["--version"]).is(0, concat!("shoclip ", env!("CARGO_PKG_VERSION"), "\n"));
}
