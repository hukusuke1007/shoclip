//! 起動中の ShoClip との受け渡し。1回の接続で、1行の頼みごとに1行の答えを返す。

use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::time::Duration;

use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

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
    Shoot {
        target: Target,
    },
    Start {
        target: Target,
        seconds: Option<u32>,
    },
    Stop,
    Last,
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
    pub fn refusal(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_error: true,
            ..Self::default()
        }
    }
}

/// 頼んで、答えを待つ。
pub(crate) fn ask(socket: &Path, ask: &Ask) -> io::Result<Answer> {
    let mut stream = UnixStream::connect(socket)?;
    send(&mut stream, ask)?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    Ok(serde_json::from_str(&line)?)
}

/// 届いた頼みごとを1つ読み、`work` の答えを返す。
///
/// # Errors
/// 相手が途中で切ったとき。
pub fn answer(mut stream: &UnixStream, work: impl FnOnce(Ask) -> Answer) -> io::Result<()> {
    stream.set_read_timeout(Some(PATIENCE))?;
    let mut line = String::new();
    BufReader::new(stream.take(LONGEST)).read_line(&mut line)?;
    let answer = match serde_json::from_str(&line) {
        Ok(ask) => work(ask),
        // 更新の前から動いている窓口と、版が違う。
        Err(error) => Answer::refusal(format!(
            "ShoClip didn’t understand the request ({error}). Restart the MCP server."
        )),
    };
    send(&mut stream, &answer)
}

fn send(to: &mut impl Write, value: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(value)?;
    line.push(b'\n');
    to.write_all(&line)
}
