//! コマンドを動かしている間だけ録画する。

use std::ffi::OsString;
use std::fs::File;
use std::io;
use std::os::unix::net::UnixStream;
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use rustix::process::{Pid, Signal, getpgrp, kill_process};
use rustix::termios::tcgetpgrp;
use shoclip_mcp::{Answer, Target, hear, record, stop};
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;

use crate::{Failure, Place, Window, keep, output, tell, window};

/// 窓が出たかを見る間隔。
const LOOK: Duration = Duration::from_millis(250);

enum Happened {
    /// コマンドが終わった
    Ended(io::Result<ExitStatus>),
    /// 録画が終わった。頼む前に終わることもある
    Filmed(Answer),
    Signalled(i32),
}

/// 録画の進み具合。
enum Film {
    /// 窓が出るのを待っている。中身は、前に見つけた窓
    Waiting(Option<Window>),
    Going(UnixStream),
    Saved,
    Missed,
}

struct Take<'a> {
    socket: &'a Path,
    place: &'a Place,
    output: Option<PathBuf>,
    film: Film,
    tell: Sender<Happened>,
    told: Receiver<Happened>,
}

/// コマンドの終了コードを返す。コマンドが成功しても、録画を保存できなければ 1 にする。
pub fn run(socket: &Path, place: &Place, command: &[OsString]) -> Result<u8, Failure> {
    let output = output(place.output.as_deref(), "mp4")?;
    let (sender, told) = channel();
    let mut take = Take {
        socket,
        place,
        output,
        film: Film::Waiting(None),
        tell: sender,
        told,
    };
    match &place.window {
        Some(name) => {
            if let Some(window) = window(socket, name)? {
                take.film(Some(window.id))?;
            }
        }
        None => take.film(None)?,
    }
    match take.spawn(command) {
        Ok(child) => Ok(take.watch(child)),
        // 録画は、接続が切れて捨てられる。
        Err(error) => Err(Failure {
            code: if error.kind() == io::ErrorKind::NotFound {
                127
            } else {
                126
            },
            text: format!("Couldn’t run {}: {error}", command[0].display()),
        }),
    }
}

impl Take<'_> {
    /// 録画を始める。最初の1枚が撮れるまで待つ。
    fn film(&mut self, window: Option<u32>) -> Result<(), String> {
        let target = Target {
            window,
            display: self.place.display,
            region: self.place.region,
        };
        let stream = record(self.socket, target).map_err(|refusal| refusal.text)?;
        let own = stream.try_clone().map_err(|error| error.to_string())?;
        let tell = self.tell.clone();
        thread::spawn(move || {
            let answer = hear(&own).unwrap_or_else(|lost| lost);
            let _ = tell.send(Happened::Filmed(answer));
        });
        self.film = Film::Going(stream);
        Ok(())
    }

    fn spawn(&self, command: &[OsString]) -> io::Result<Child> {
        // Ctrl+C で一緒に終わると、録画を保存できない。
        let mut signals = Signals::new([SIGINT, SIGTERM, SIGHUP])?;
        let tell = self.tell.clone();
        thread::spawn(move || {
            for signal in signals.forever() {
                let _ = tell.send(Happened::Signalled(signal));
            }
        });
        Command::new(&command[0]).args(&command[1..]).spawn()
    }

    fn watch(mut self, mut child: Child) -> u8 {
        let pid = child.id();
        let tell = self.tell.clone();
        thread::spawn(move || tell.send(Happened::Ended(child.wait())));
        let status = loop {
            match self.next() {
                Some(Happened::Ended(status)) => break status,
                Some(Happened::Filmed(answer)) => self.filmed(&answer, true),
                Some(Happened::Signalled(signal)) => forward(signal, pid),
                None => self.look(),
            }
        };
        self.finish();
        let code = match status {
            Ok(status) => exit_code(status),
            Err(error) => {
                crate::tell(error);
                1
            }
        };
        if code == 0 && !matches!(self.film, Film::Saved) {
            1
        } else {
            code
        }
    }

    /// 次に起きたこと。窓を待っている間は、見に行く時刻になったら `None` を返す。
    fn next(&self) -> Option<Happened> {
        let wait = if matches!(self.film, Film::Waiting(_)) {
            LOOK
        } else {
            Duration::MAX
        };
        self.told.recv_timeout(wait).ok()
    }

    /// 窓が出ていたら、録画を始める。
    fn look(&mut self) {
        let (Some(name), Film::Waiting(before)) = (&self.place.window, &self.film) else {
            return;
        };
        let begun = match window(self.socket, name) {
            // 開いた直後に大きさを変えるアプリがある。落ち着くまで待つ。
            Ok(Some(found)) if before.as_ref() == Some(&found) => self.film(Some(found.id)),
            Ok(found) => {
                self.film = Film::Waiting(found);
                Ok(())
            }
            Err(error) => Err(error),
        };
        if let Err(error) = begun {
            tell(error);
            self.film = Film::Missed;
        }
    }

    /// 録画が終わった。`is_early` は、コマンドより先に終わったか。
    fn filmed(&mut self, answer: &Answer, is_early: bool) {
        if is_early {
            tell("The recording ended before the command did.");
        }
        let kept = if answer.is_error {
            Err(answer.text.clone())
        } else {
            keep(&answer.text, self.output.as_deref())
        };
        self.film = match kept {
            Ok(file) => {
                tell(format!("Saved the recording to {}", file.display()));
                Film::Saved
            }
            Err(error) => {
                tell(error);
                Film::Missed
            }
        };
    }

    /// コマンドが終わったので、録画を止めて保存する。
    fn finish(&mut self) {
        if let (Film::Waiting(_), Some(name)) = (&self.film, &self.place.window) {
            tell(format!(
                "No window matching “{name}” opened while the command ran, so nothing was recorded."
            ));
        }
        if let Film::Going(stream) = &self.film {
            stop(stream);
        }
        while matches!(self.film, Film::Going(_)) {
            match self.next() {
                Some(Happened::Filmed(answer)) => self.filmed(&answer, false),
                // 保存を待たずに終わる。
                Some(Happened::Signalled(signal)) => std::process::exit(128 + signal),
                _ => {}
            }
        }
    }
}

/// 届いたシグナルを、コマンドにも送る。
fn forward(signal: i32, pid: u32) {
    // 端末の Ctrl+C は、コマンドにも届いている。2回届くと、片付けずに終わるコマンドがある。
    if signal == SIGINT && is_foreground() {
        return;
    }
    let pid = i32::try_from(pid).ok().and_then(Pid::from_raw);
    if let (Some(pid), Some(signal)) = (pid, Signal::from_named_raw(signal)) {
        let _ = kill_process(pid, signal);
    }
}

/// 端末の Ctrl+C が届く所で動いているか。
fn is_foreground() -> bool {
    File::open("/dev/tty")
        .ok()
        .and_then(|terminal| tcgetpgrp(terminal).ok())
        .is_some_and(|group| group == getpgrp())
}

/// シェルと同じ数え方にする。
fn exit_code(status: ExitStatus) -> u8 {
    let code = status
        .code()
        .or_else(|| Some(128 + status.signal()?))
        .and_then(|code| u8::try_from(code).ok());
    code.unwrap_or(1)
}
