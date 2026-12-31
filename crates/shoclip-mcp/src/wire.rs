//! 起動中の ShoClip との受け渡し。1回の接続で、1行の頼みごとに1行の答えを返す。
//!
//! 録画の間つなぎ続ける [`Ask::Record`] だけは、始まったときと終わったときの2行を返す。
//!
//! アプリを入れ替えた後も、エージェントが起動した前の版の窓口は動き続ける。項目を足すときは、なくても読めるように
//! する。

use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// これより長い頼みごとはない。
const LONGEST: u64 = 64 * 1024;
/// つないだまま何も送らない相手を、待ち続けない。
const PATIENCE: Duration = Duration::from_secs(5);

/// A part of the target, in points from its top-left corner.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Region {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// What to capture. With neither window nor display, it’s the main display.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Target {
    /// Window ID from list_targets
    pub window: Option<u32>,
    /// Display ID from list_targets
    pub display: Option<u32>,
    /// Capture only this part of the window or display
    pub region: Option<Region>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Ask {
    List,
    /// 名前か ID に当てはまる窓。`host` は、頼んだコマンドを動かしているアプリのバンドル ID
    Find {
        name: String,
        host: Option<String>,
    },
    Shoot {
        target: Target,
        /// 見せる画像を添えず、ファイルの場所だけを答える
        #[serde(default)]
        only_file: bool,
    },
    Start {
        target: Target,
        seconds: Option<u32>,
        /// 頼んだ窓口のプロセス。止めるときに、ほかが頼んだ録画と取り違えない
        #[serde(default)]
        by: Option<u32>,
    },
    /// 録画の結果を聞く。長さを頼んだ録画は、そこまで撮ってから答える
    Stop {
        #[serde(default)]
        by: Option<u32>,
        /// 頼んだ長さを待たずに止める
        #[serde(default)]
        now: bool,
    },
    /// つないでいる間だけ録画する
    Record {
        target: Target,
    },
    Last {
        #[serde(default)]
        only_file: bool,
    },
    Folders,
}

/// エージェントがそのまま読む文と、一緒に見せる画像。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Answer {
    pub text: String,
    #[serde(default)]
    pub images: Vec<PathBuf>,
    #[serde(default)]
    pub is_error: bool,
}

impl Answer {
    #[must_use]
    pub fn new(text: impl ToString) -> Self {
        Self {
            text: text.to_string(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn refusal(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_error: true,
            ..Self::default()
        }
    }
}

/// 頼んで、答えを待つ。つながらなければ、その理由を答えにする。
#[must_use]
pub fn ask(socket: &Path, ask: &Ask) -> Answer {
    let asked = connect(socket).and_then(|mut stream| {
        send(&mut stream, ask).map_err(|_| lost())?;
        hear(&stream)
    });
    asked.unwrap_or_else(|answer| answer)
}

/// 録画を始めてもらう。返した接続を閉じると、録画は捨てられる。
///
/// # Errors
/// 録画を始められなかったとき。その理由を返す。
pub fn record(socket: &Path, target: Target) -> Result<UnixStream, Answer> {
    let mut stream = connect(socket)?;
    send(&mut stream, &Ask::Record { target }).map_err(|_| lost())?;
    let begun = hear(&stream)?;
    if begun.is_error {
        Err(begun)
    } else {
        Ok(stream)
    }
}

/// [`record`] の録画を止めて、保存してもらう。もう終わっていれば、何も起きない。
pub fn stop(mut stream: &UnixStream) {
    let _ = stream.write_all(b"\n");
}

/// 1行の答えを待つ。
///
/// # Errors
/// 答える前に、ShoClip が終わったとき。
pub fn hear(stream: &UnixStream) -> Result<Answer, Answer> {
    let mut line = String::new();
    let read = BufReader::new(stream).read_line(&mut line);
    read.map_err(|_| lost())?;
    serde_json::from_str(&line).map_err(|_| lost())
}

fn lost() -> Answer {
    Answer::refusal("ShoClip quit before it could answer.")
}

fn connect(socket: &Path) -> Result<UnixStream, Answer> {
    UnixStream::connect(socket).map_err(|error| {
        Answer::refusal(match error.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused if is_off(socket) => OFF.into(),
            io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused => CLOSED.into(),
            io::ErrorKind::PermissionDenied => format!(
                "Not allowed to connect to ShoClip. If this runs in a sandbox, allow the Unix socket {}",
                socket.display()
            ),
            _ => format!("Couldn’t connect to ShoClip: {error}"),
        })
    })
}

const CLOSED: &str = "ShoClip isn’t running. Open it with: open -a ShoClip";
const OFF: &str = "Capturing via MCP and commands is turned off in ShoClip. The user can turn on \
“Allow capturing via MCP and commands” (in Japanese, 「MCP とコマンドでの撮影を許可」) in Settings > Agents.";

/// 設定で切っている間は、受付がない。起動していないときと見分けるために、受付の隣にある設定を読む。
fn is_off(socket: &Path) -> bool {
    let settings = std::fs::read(socket.with_file_name("settings.json"));
    settings
        .ok()
        .and_then(|text| serde_json::from_slice::<Value>(&text).ok())
        .is_some_and(|record| record["settings"]["allowsAgents"] == false)
}

/// 届いた頼みごとを1つ読み、`work` の答えを返す。
///
/// # Errors
/// 相手が途中で切ったとき。
pub fn answer(stream: &UnixStream, work: impl FnOnce(Ask) -> Answer) -> io::Result<()> {
    stream.set_read_timeout(Some(PATIENCE))?;
    let mut line = String::new();
    BufReader::new(stream.take(LONGEST)).read_line(&mut line)?;
    say(
        stream,
        &match serde_json::from_str(&line) {
            Ok(ask) => work(ask),
            // 更新の前から動いている窓口やアプリと、版が違う。
            Err(error) => Answer::refusal(format!(
                "ShoClip didn’t understand the request ({error}). Quit and reopen ShoClip. If you’re using \
                 MCP, restart the MCP server too."
            )),
        },
    )
}

/// 答えを1つ送る。
///
/// # Errors
/// 相手が切っているとき。
pub fn say(mut stream: &UnixStream, answer: &Answer) -> io::Result<()> {
    send(&mut stream, answer)
}

/// [`record`] の相手が、止めるように言うのを待つ。言わずに切ったら `false` を返す。
#[must_use]
pub fn hears_stop(stream: &UnixStream) -> bool {
    let mut one = [0];
    stream.set_read_timeout(None).is_ok() && matches!((&*stream).read(&mut one), Ok(1))
}

fn send(to: &mut impl Write, value: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(value)?;
    line.push(b'\n');
    to.write_all(&line)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 前の版の窓口が送る形。アプリを入れ替えても、エージェントが起動し直すまで届く。
    #[test]
    fn requests_from_the_previous_version_are_still_understood() {
        let read = |text| serde_json::from_str::<Ask>(text).unwrap();
        let target = Target {
            window: Some(7),
            ..Target::default()
        };
        assert_eq!(read(r#"{"type":"list"}"#), Ask::List);
        assert_eq!(
            read(r#"{"type":"shoot","target":{"window":7,"display":null,"region":null}}"#),
            Ask::Shoot {
                target,
                only_file: false
            }
        );
        assert_eq!(
            read(r#"{"type":"start","target":{"window":7},"seconds":3}"#),
            Ask::Start {
                target,
                seconds: Some(3),
                by: None
            }
        );
        assert_eq!(
            read(r#"{"type":"stop","by":9}"#),
            Ask::Stop {
                by: Some(9),
                now: false
            }
        );
        let unnamed = Ask::Stop {
            by: None,
            now: false,
        };
        assert_eq!(read(r#"{"type":"stop"}"#), unnamed);
        assert_eq!(read(r#"{"type":"last"}"#), Ask::Last { only_file: false });
    }

    #[test]
    fn a_closed_door_says_whether_it_was_turned_off() {
        let root = tempfile::tempdir().unwrap();
        let socket = root.path().join("agent.sock");
        let away = ask(&socket, &Ask::List);
        assert!(
            away.is_error && away.text.contains("open -a ShoClip"),
            "{away:?}"
        );

        let settings = root.path().join("settings.json");
        std::fs::write(&settings, r#"{"settings":{"allowsAgents":true}}"#).unwrap();
        assert_eq!(ask(&socket, &Ask::List), away);
        std::fs::write(&settings, r#"{"settings":{"allowsAgents":false}}"#).unwrap();
        let off = ask(&socket, &Ask::List);
        assert!(
            off.is_error && off.text.contains("Settings > Agents"),
            "{off:?}"
        );
    }
}
