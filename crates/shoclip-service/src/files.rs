//! 設定のファイル、撮っている途中のファイル、できた動画の置き場所。

use std::fs::{self, File};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};
use shoclip_core::name;
use shoclip_core::settings::Settings;

/// 保存できなかった録画と、エージェントやコマンドのために撮ったものを、残しておく日数。
pub(crate) const KEPT_DAYS: u64 = 7;
const KEEP: Duration = Duration::from_secs(KEPT_DAYS * 24 * 60 * 60);
/// 同じ秒の名前がこれより多くあるのは、何かがおかしい。
const MOST_NAMES: u32 = 1000;

/// 残しておくもの。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct Record {
    pub settings: Settings,
    /// 最後に保存した動画
    pub last: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct Files {
    config: PathBuf,
    recordings: PathBuf,
    frames: PathBuf,
}

/// 動画を保存先に置けなかった。動画は元の場所に残っている。
#[derive(Debug)]
pub struct NotPlaced(pub io::Error);

impl Files {
    /// `config` に設定を、`cache` に撮っている途中のファイルを置く。
    ///
    /// # Errors
    /// フォルダを作れないとき。
    pub fn new(config: &Path, cache: &Path) -> io::Result<Self> {
        let (recordings, frames) = (cache.join("recordings"), cache.join("frames"));
        for folder in [config, &recordings, &frames] {
            fs::create_dir_all(folder)?;
        }
        Ok(Self {
            config: config.join("settings.json"),
            recordings,
            frames,
        })
    }

    /// 読めなければ、初めの設定にする。ファイルがあるのに読めないときは、切っていたかもしれないので、
    /// エージェントの撮影は許さない。
    pub(crate) fn load(&self) -> Record {
        let read = fs::read(&self.config);
        let is_first = matches!(&read, Err(error) if error.kind() == io::ErrorKind::NotFound);
        let known = read
            .ok()
            .and_then(|text| serde_json::from_slice::<Record>(&text).ok());
        let is_lost = known.is_none() && !is_first;
        let mut record = known.unwrap_or_default();
        record.settings = record.settings.repaired();
        if is_lost {
            record.settings.allows_agents = false;
        }
        record
    }

    /// 書いている途中で止まっても、前の設定が残るように、別のファイルに書いてから置き換える。
    pub(crate) fn save(&self, record: &Record) -> io::Result<()> {
        let next = self.config.with_extension("json.new");
        let file = File::create(&next)?;
        serde_json::to_writer_pretty(&file, record)?;
        file.sync_all()?;
        fs::rename(next, &self.config)
    }

    /// 撮っている途中のファイル。残っている録画と重ならない名前を返す。
    #[must_use]
    pub fn recording(&self, id: u64, extension: &str) -> PathBuf {
        let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
        let now = now.unwrap_or_default().as_millis();
        existing(&self.recordings).join(format!("{now}-{id}.{extension}"))
    }

    /// エージェントに渡すコマの画像を置く場所。貼り付けた後に読まれるので、しばらく残す。
    #[must_use]
    pub fn frames(&self) -> &Path {
        existing(&self.frames)
    }

    /// エージェントのために撮ったものを置く、まだない名前。
    #[must_use]
    pub fn fresh_frame(&self, stem: &str, extension: &str) -> PathBuf {
        let names = (1..=MOST_NAMES).map(|number| name::numbered(stem, number, extension));
        let mut files = names.map(|name| self.frames().join(name));
        files.find(|file| !file.exists()).unwrap_or_default()
    }

    /// 途中で終わった録画、保存できなかった録画、コマの画像のうち、古いものを消す。
    pub fn sweep(&self) {
        let entries = [&self.recordings, &self.frames]
            .into_iter()
            .flat_map(fs::read_dir);
        for entry in entries.flatten().flatten() {
            let age = entry
                .metadata()
                .and_then(|data| data.modified())
                .map(|at| SystemTime::now().duration_since(at).unwrap_or_default());
            if age.is_ok_and(|age| age > KEEP) {
                let _ = fs::remove_file(entry.path());
            }
        }
    }
}

/// 動いている間に、掃除などで消されても作り直す。
fn existing(folder: &Path) -> &Path {
    // 作れなければ、書くときに分かる。
    let _ = fs::create_dir_all(folder);
    folder
}

/// 動画を `folder` に移す。同じ名前があれば番号を付け、すでにあるファイルは上書きしない。
///
/// # Errors
/// `folder` に書けないとき。`from` は残る。
pub fn place(from: &Path, folder: &Path, stem: &str) -> Result<PathBuf, NotPlaced> {
    let extension = from
        .extension()
        .and_then(|one| one.to_str())
        .unwrap_or("mp4");
    for number in 1..=MOST_NAMES {
        let to = folder.join(name::numbered(stem, number, extension));
        // 同じディスクならすぐ終わる。別のディスクやネットワークの先なら写す。
        let placed = fs::hard_link(from, &to).or_else(|error| match error.kind() {
            io::ErrorKind::AlreadyExists => Err(error),
            _ => copy(from, &to),
        });
        match placed {
            Ok(()) => {
                let _ = fs::remove_file(from);
                return Ok(to);
            }
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(NotPlaced(error)),
        }
    }
    Err(NotPlaced(io::ErrorKind::AlreadyExists.into()))
}

fn copy(from: &Path, to: &Path) -> io::Result<()> {
    // 名前を先に取り、別の名前に写してから置き換える。途中で終わっても、できた動画に見えるものを残さない。
    File::create_new(to)?;
    let copied = copy_beside(from, to).and_then(|part| {
        fs::rename(&part, to).inspect_err(|_| {
            let _ = fs::remove_file(&part);
        })
    });
    if copied.is_err() {
        let _ = fs::remove_file(to);
    }
    copied
}

/// 共有フォルダによっては、ディスクまで書いたかを確かめる頼みに対応しない。写し終えてはいるので、失敗にしない。
fn flushed(result: io::Result<()>) -> io::Result<()> {
    /// `EINVAL`、`ENOTTY`、`ENOTSUP`、`EOPNOTSUPP`
    const NOT_SUPPORTED: [i32; 4] = [22, 25, 45, 102];
    result.or_else(|error| match error.raw_os_error() {
        Some(code) if NOT_SUPPORTED.contains(&code) => Ok(()),
        _ => Err(error),
    })
}

/// `to` と同じフォルダに、隠しファイルとして写す。
fn copy_beside(from: &Path, to: &Path) -> io::Result<PathBuf> {
    // 共有フォルダでは、ほかの人が先に同じ名前のリンクを置ける。推測できない名前にし、あれば開かない。
    let random = RandomState::new().build_hasher().finish();
    let part = to.with_file_name(format!(".shoclip-{random:016x}.part"));
    let mut source = File::open(from)?;
    let mut target =
        File::create_new(&part).map_err(|error| io::Error::other(error.to_string()))?;
    let copied = io::copy(&mut source, &mut target).and_then(|_| flushed(target.sync_all()));
    copied.map(|()| part.clone()).inspect_err(|_| {
        let _ = fs::remove_file(&part);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use shoclip_core::session::Kind;
    use shoclip_core::settings::Folder;

    fn files(root: &Path) -> Files {
        Files::new(&root.join("config"), &root.join("cache")).unwrap()
    }

    fn recorded(files: &Files, text: &str) -> PathBuf {
        let file = files.recording(1, "mp4");
        fs::write(&file, text).unwrap();
        file
    }

    #[test]
    fn a_clip_never_replaces_another_file() {
        let root = tempfile::tempdir().unwrap();
        let (files, folder) = (files(root.path()), root.path().join("desktop"));
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("clip.mp4"), "前からある").unwrap();

        let second = place(&recorded(&files, "2"), &folder, "clip").unwrap();
        let third = place(&recorded(&files, "3"), &folder, "clip").unwrap();

        assert_eq!(second, folder.join("clip 2.mp4"));
        assert_eq!(third, folder.join("clip 3.mp4"));
        assert_eq!(
            fs::read_to_string(folder.join("clip.mp4")).unwrap(),
            "前からある"
        );
        assert_eq!(fs::read_to_string(second).unwrap(), "2");
        assert_eq!(
            fs::read_dir(root.path().join("cache/recordings"))
                .unwrap()
                .count(),
            0
        );
    }

    #[test]
    fn a_copy_never_replaces_another_file() {
        let root = tempfile::tempdir().unwrap();
        let (from, to) = (root.path().join("from"), root.path().join("to"));
        fs::write(&from, "新しい").unwrap();
        fs::write(&to, "前からある").unwrap();

        assert_eq!(
            copy(&from, &to).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read_to_string(&to).unwrap(), "前からある");
    }

    #[test]
    fn a_copy_leaves_nothing_but_the_finished_clip() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join("外付け");
        fs::create_dir(&folder).unwrap();
        let names = || {
            let entries = fs::read_dir(&folder).unwrap().flatten();
            entries.map(|one| one.file_name()).collect::<Vec<_>>()
        };

        assert!(copy(&root.path().join("ない"), &folder.join("clip.mp4")).is_err());
        assert!(names().is_empty());

        fs::write(root.path().join("from"), "録画").unwrap();
        copy(&root.path().join("from"), &folder.join("clip.mp4")).unwrap();
        assert_eq!(names(), ["clip.mp4"]);
    }

    #[test]
    fn a_share_that_cannot_flush_still_receives_the_clip() {
        assert!(flushed(Err(io::Error::from_raw_os_error(45))).is_ok());
        // ディスクがいっぱい。
        assert!(flushed(Err(io::Error::from_raw_os_error(28))).is_err());
    }

    /// 保存できなかった録画は、次の起動で同じ番号の録画を始めても残る。
    #[test]
    fn recordings_never_share_a_name() {
        let root = tempfile::tempdir().unwrap();
        let first = recorded(&files(root.path()), "残した録画");
        std::thread::sleep(Duration::from_millis(2));
        let second = files(root.path()).recording(1, "mp4");

        assert_ne!(first, second);
        assert!(first.exists());
    }

    #[test]
    fn folders_come_back_after_a_cleaner_removes_them() {
        let root = tempfile::tempdir().unwrap();
        let files = files(root.path());
        fs::remove_dir_all(root.path().join("cache")).unwrap();

        fs::write(files.recording(1, "mp4"), "").unwrap();
        assert!(files.frames().is_dir());
    }

    #[test]
    fn a_clip_that_cannot_be_placed_stays() {
        let root = tempfile::tempdir().unwrap();
        let files = files(root.path());
        let from = recorded(&files, "録画");

        assert!(place(&from, &root.path().join("ない"), "clip").is_err());
        assert_eq!(fs::read_to_string(from).unwrap(), "録画");
    }

    #[test]
    fn only_old_leftovers_are_swept() {
        let root = tempfile::tempdir().unwrap();
        let files = files(root.path());
        let (old, new) = (files.recording(1, "mp4"), files.recording(2, "mp4"));
        fs::write(&new, "").unwrap();
        let long_ago = SystemTime::now() - KEEP - Duration::from_secs(60);
        File::create(&old).unwrap().set_modified(long_ago).unwrap();
        files.sweep();

        assert!(!old.exists());
        assert!(new.exists());
    }

    /// エージェントの撮影だけは、切っていたかもしれないので許さない。
    #[test]
    fn a_broken_file_becomes_the_first_settings_without_agents() {
        let root = tempfile::tempdir().unwrap();
        let files = files(root.path());
        assert_eq!(files.load().settings, Settings::default());

        let mut closed = Settings::default();
        closed.allows_agents = false;
        for text in ["", "{", r#"{"settings":{"mp4Rate":0,"allowsAgents":"?"}}"#] {
            fs::write(root.path().join("config/settings.json"), text).unwrap();
            assert_eq!(files.load().settings, closed, "{text}");
        }
    }

    /// 新しい版から戻したときなど。
    #[test]
    fn one_unreadable_value_does_not_take_the_others_with_it() {
        let root = tempfile::tempdir().unwrap();
        let files = files(root.path());
        let text = r#"{"settings":{"format":"webm","mp4Rate":-1,"folder":{"other":"/clips"},
            "shortcut":{"key":"KeyR"}},"last":"/clips/a.mp4"}"#;
        fs::write(root.path().join("config/settings.json"), text).unwrap();
        let record = files.load();

        assert_eq!(
            record.settings.folder(Kind::Video),
            &Folder::Other("/clips".into())
        );
        assert_eq!(record.last, Some("/clips/a.mp4".into()));
        let first = Settings::default();
        assert_eq!(record.settings.mp4_rate, first.mp4_rate);
        assert_eq!(record.settings.shortcut, first.shortcut);
    }
}
