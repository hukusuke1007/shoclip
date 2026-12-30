//! 画面を撮る許可。
//!
//! 一度許してもらうと合言葉が届き、次からは確認なしで撮れる。合言葉は1回しか使えず、撮るたびに新しくなる。

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use crate::cast::{Cast, Cursor};

/// 合言葉を置くファイル。あれば、許してもらっている。合言葉をもらえなかったときは空にする。
static FILE: Mutex<Option<PathBuf>> = Mutex::new(None);

fn file() -> MutexGuard<'static, Option<PathBuf>> {
    FILE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// 合言葉を覚えておく場所を決める。
pub fn keep_in(place: PathBuf) {
    *file() = Some(place);
}

#[must_use]
pub fn is_allowed() -> bool {
    file().as_ref().is_some_and(|file| file.exists())
}

pub(crate) fn token() -> Option<String> {
    let token = fs::read_to_string(file().as_ref()?).ok()?;
    (!token.is_empty()).then_some(token)
}

/// 許してもらえたことと、次に使う合言葉を覚える。
pub(crate) fn keep(token: Option<&str>) {
    let Some(file) = file().clone() else { return };
    // 途中で終わっても、合言葉を失わない。
    let made = file.with_extension("new");
    let write = || -> io::Result<()> {
        let mut to = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&made)?;
        to.write_all(token.unwrap_or_default().as_bytes())?;
        fs::rename(&made, &file)
    };
    if let Err(error) = write() {
        eprintln!("撮影の許可を覚えられませんでした: {error}");
    }
}

/// もう使えない合言葉を忘れる。許してもらったことは覚えておく。
pub(crate) fn forget() {
    if is_allowed() {
        keep(None);
    }
}

/// 確認の窓を出して、許してもらえたかを `done` に渡す。`done` は、別のスレッドで動く。
pub fn ask(done: impl FnOnce(bool) + Send + 'static) {
    thread::spawn(move || {
        let is_allowed = match Cast::open(Cursor::Hidden) {
            Ok(_) => true,
            Err(refused) => {
                eprintln!("画面を撮る許可をもらえませんでした: {refused:?}");
                false
            }
        };
        done(is_allowed);
    });
}
