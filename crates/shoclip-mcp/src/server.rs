//! MCP の道具。説明は、エージェントが使い方を決めるために読む。

use std::io;
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, ContentBlock, Implementation, ServerCapabilities, ServerConfig};
use rmcp::schemars::{self, JsonSchema};
use rmcp::transport::stdio;
use rmcp::{ServerHandler, ServiceExt, tool, tool_handler, tool_router};
use serde::Deserialize;

use crate::wire::{Ask, Region, Target, ask};

#[cfg(target_os = "linux")]
const INSTRUCTIONS: &str = "ShoClip captures this computer’s screen. Use take_screenshot to check how \
something looks, and start_recording / stop_recording to check how it moves. When the user \
mentions something they just captured, use get_last_capture. On Linux it can’t see windows: \
list_targets returns displays only, and the window argument is refused. To capture less than a whole \
display, take a screenshot of the display first, and then pass the region you need.";

#[cfg(not(target_os = "linux"))]
const INSTRUCTIONS: &str = "ShoClip captures this Mac’s screen. Use take_screenshot to check how \
something looks, and start_recording / stop_recording to check how it moves. When the user \
mentions something they just captured, use get_last_capture. For a screenshot, prefer a window \
over a whole display: only that window is captured, even when other windows cover it. If it’s \
completely hidden, though, it may come out blank or out of date. A recording of a window is \
different. It records that area of the screen, so other windows on top of it are recorded too.";

struct Server {
    socket: PathBuf,
}

/// 知らない名前の指定は断る。無視すると、窓のつもりでメインディスプレイの全体を撮る。
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Recording {
    /// Window ID from list_targets
    window: Option<u32>,
    /// Display ID from list_targets
    display: Option<u32>,
    /// Record only this part of the window or display
    region: Option<Region>,
    /// Record for this many seconds, 600 at most. If omitted, it records until you call stop_recording,
    /// up to 120 seconds
    seconds: Option<u32>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct Stopping {
    /// End the recording right away, even if the seconds passed to start_recording haven’t gone by
    now: Option<bool>,
}

#[tool_router]
impl Server {
    #[tool(
        description = "List the displays and the windows that are open, with the IDs the other tools take.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn list_targets(&self) -> CallToolResult {
        self.ask(Ask::List).await
    }

    #[tool(
        description = "Take a screenshot of a window, a display, or a part of either. With neither window \
            nor display, it captures the main display: all of it, unless you pass a region. Returns the \
            image, shrunk to at most 1568 px on the long side, and the path of the full-size PNG. If small \
            text is hard to read, pass a region. A window is captured even if other windows cover it. If \
            they hide it completely, the result has a note, because it may be blank or out of date.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn take_screenshot(&self, Parameters(target): Parameters<Target>) -> CallToolResult {
        self.ask(Ask::Shoot {
            target,
            only_file: false,
        })
        .await
    }

    #[tool(
        description = "Start recording a window’s area, a display, or a part of either, and return once \
            it’s recording. With neither window nor display, it records the main display: all of it, \
            unless you pass a region. For a window, it records whatever is visible at the window’s \
            current position, including other windows on top of it. A red frame shows the user what is \
            being recorded, and they can stop it at any time. Call stop_recording to get the result.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = false
        )
    )]
    async fn start_recording(&self, Parameters(one): Parameters<Recording>) -> CallToolResult {
        let target = Target {
            window: one.window,
            display: one.display,
            region: one.region,
        };
        self.ask(Ask::Start {
            target,
            seconds: one.seconds,
            by: Some(std::process::id()),
        })
        .await
    }

    #[tool(
        description = "Get the result of the recording that start_recording began. If you passed seconds, it \
            waits until they have gone by, so you can call it right after start_recording. Otherwise, it \
            stops the recording. Returns images that show, with timestamps, the moments when the screen \
            changed, and the path of the MP4 in case you can watch videos. Also returns the result if the \
            recording has already ended.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            open_world_hint = false
        )
    )]
    async fn stop_recording(&self, Parameters(one): Parameters<Stopping>) -> CallToolResult {
        self.ask(Ask::Stop {
            by: Some(std::process::id()),
            now: one.now.unwrap_or(false),
        })
        .await
    }

    #[tool(
        description = "Get the last image or video the user captured with ShoClip themselves. A video comes \
            as images that show, with timestamps, the moments when the screen changed. Also returns the \
            path of the original file.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn get_last_capture(&self) -> CallToolResult {
        self.ask(Ask::Last { only_file: false }).await
    }

    #[tool(
        description = "Get the folders where ShoClip saves what the user captures, as absolute paths. \
            “captures” is a different place: what agents and the shoclip command capture goes there, and is \
            deleted after 7 days.",
        annotations(read_only_hint = true, open_world_hint = false)
    )]
    async fn get_save_folders(&self) -> CallToolResult {
        self.ask(Ask::Folders).await
    }
}

impl Server {
    async fn ask(&self, wanted: Ask) -> CallToolResult {
        let socket = self.socket.clone();
        let work = tokio::task::spawn_blocking(move || tell(&socket, &wanted));
        work.await
            .unwrap_or_else(|error| refusal(format!("ShoClip’s MCP server failed: {error}")))
    }
}

#[tool_handler]
impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        let own = Implementation::new("shoclip", env!("CARGO_PKG_VERSION"));
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(own)
            .with_instructions(INSTRUCTIONS)
    }
}

fn tell(socket: &Path, wanted: &Ask) -> CallToolResult {
    let answer = ask(socket, wanted);
    if answer.is_error {
        return refusal(answer.text);
    }
    let mut content = vec![ContentBlock::text(answer.text)];
    for file in &answer.images {
        content.push(match std::fs::read(file) {
            Ok(image) => ContentBlock::image(STANDARD.encode(image), "image/png"),
            Err(error) => ContentBlock::text(format!("Couldn’t read {}: {error}", file.display())),
        });
    }
    CallToolResult::success(content)
}

fn refusal(text: String) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(text)])
}

/// 標準入出力で、相手が閉じるまで答える。
///
/// # Errors
/// 始められないとき。
pub fn serve(socket: PathBuf) -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let served = runtime.block_on(async {
        let running = Server { socket }.serve(stdio()).await;
        running
            .map_err(io::Error::other)?
            .waiting()
            .await
            .map_err(io::Error::other)
    });
    // 標準入力を読んでいるスレッドは止められない。待たずに終わる。
    runtime.shutdown_background();
    served.map(|_| ())
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;

    use serde_json::{Value, json};
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, duplex};

    use super::*;
    use crate::wire::{Answer, answer};

    /// 窓口に `sent` を順に送り、それぞれの答えを受け取る。`id` のないものは、答えを待たない。
    fn talk(socket: PathBuf, sent: &[Value]) -> Vec<Value> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let (near, far) = duplex(1 << 20);
            tokio::spawn(async move {
                let running = Server { socket }.serve(far).await;
                running.unwrap().waiting().await.unwrap();
            });
            let (from, mut to) = tokio::io::split(near);
            let mut lines = BufReader::new(from).lines();
            let mut answers = Vec::new();
            for one in sent {
                to.write_all(format!("{one}\n").as_bytes()).await.unwrap();
                if one["id"].is_number() {
                    let line = lines.next_line().await.unwrap().unwrap();
                    answers.push(serde_json::from_str(&line).unwrap());
                }
            }
            answers
        })
    }

    /// 決まった答えを返す、偽の ShoClip。
    fn fake(socket: &Path, image: &Path) {
        let listener = UnixListener::bind(socket).unwrap();
        let image = image.to_owned();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let _ = answer(&stream, |ask| match ask {
                    Ask::Shoot { target, .. } => Answer {
                        text: format!("{target:?}"),
                        images: vec![image.clone()],
                        is_error: false,
                    },
                    Ask::Start { target, by, .. } => Answer::new(format!("{target:?} {by:?}")),
                    Ask::Stop { now, .. } => Answer::new(now),
                    Ask::Folders => Answer::new(r#"{"images":{}}"#),
                    _ => Answer::refusal("no"),
                });
            }
        });
    }

    fn call(id: u32, name: &str, arguments: Value) -> Value {
        json!({"jsonrpc": "2.0", "id": id, "method": "tools/call",
               "params": {"name": name, "arguments": arguments}})
    }

    /// 偽の ShoClip につなぎ、道具の一覧を聞いてから `calls` を送る。
    fn greet(calls: &[Value]) -> Vec<Value> {
        let root = tempfile::tempdir().unwrap();
        let (socket, image) = (root.path().join("a.sock"), root.path().join("a.png"));
        std::fs::write(&image, "PNG").unwrap();
        fake(&socket, &image);
        let hello = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
                "protocolVersion": "2025-11-25", "capabilities": {},
                "clientInfo": {"name": "test", "version": "1"}}}),
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
        ];
        talk(socket, &[&hello, calls].concat())
    }

    const SHOOT: &str = "take_screenshot";
    const RECORD: &str = "start_recording";
    const STOP: &str = "stop_recording";

    /// 接続の手順がある、2025-11-25 までの版。
    #[test]
    fn agents_with_a_handshake_can_take_a_screenshot() {
        let answers = greet(&[
            call(3, SHOOT, json!({"window": 7})),
            call(4, "get_last_capture", json!({})),
            call(5, "get_save_folders", json!({})),
        ]);

        assert_eq!(answers[0]["result"]["protocolVersion"], "2025-11-25");
        assert_eq!(answers[0]["result"]["serverInfo"]["name"], "shoclip");
        let tools = answers[1]["result"]["tools"].as_array().unwrap();
        let mut names: Vec<_> = tools.iter().map(|one| one["name"].as_str()).collect();
        names.sort_unstable();
        assert_eq!(
            names.into_iter().flatten().collect::<Vec<_>>(),
            [
                "get_last_capture",
                "get_save_folders",
                "list_targets",
                RECORD,
                STOP,
                SHOOT
            ]
        );
        let content = &answers[2]["result"]["content"];
        assert!(content[0]["text"].as_str().unwrap().contains("Some(7)"));
        assert_eq!(content[1]["mimeType"], "image/png");
        assert_eq!(content[1]["data"], STANDARD.encode("PNG"));
        assert_eq!(answers[3]["result"]["isError"], true);
        assert_eq!(
            answers[4]["result"]["content"][0]["text"],
            r#"{"images":{}}"#
        );
    }

    /// 名前を間違えた指定を無視すると、窓のつもりで画面全体を撮る。
    #[test]
    fn a_misspelled_target_is_refused_instead_of_capturing_the_whole_display() {
        let answers = greet(&[
            call(3, SHOOT, json!({"windowId": 7})),
            call(4, RECORD, json!({"windowId": 7})),
            call(5, RECORD, json!({"window": 7, "seconds": 3})),
        ]);

        for one in answers[1]["result"]["tools"].as_array().unwrap() {
            if [SHOOT, RECORD].contains(&one["name"].as_str().unwrap()) {
                assert_eq!(one["inputSchema"]["additionalProperties"], false, "{one}");
            }
        }
        for refused in &answers[2..4] {
            assert!(refused.to_string().contains("windowId"), "{refused}");
        }
        let started = &answers[4]["result"]["content"][0]["text"];
        let started = started.as_str().unwrap();
        assert!(started.contains("Some(7)"), "{started}");
        // 止めるときに、ほかの窓口の録画と見分ける。
        let own = format!("Some({})", std::process::id());
        assert!(started.ends_with(&own), "{started}");
    }

    /// 前の版の `stop_recording` には指定がなく、`arguments` を送らないエージェントもいる。
    #[test]
    fn a_recording_is_cut_short_only_when_the_agent_says_so() {
        let bare =
            json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": STOP}});
        let answers = greet(&[
            bare,
            call(4, STOP, json!({})),
            call(5, STOP, json!({"now": null})),
            call(6, STOP, json!({"now": true})),
        ]);

        let said = answers[2..].iter();
        let said = said.map(|one| one["result"]["content"][0]["text"].as_str());
        assert_eq!(
            said.flatten().collect::<Vec<_>>(),
            ["false", "false", "false", "true"]
        );
    }

    /// 接続の手順がない、2026-07-28 の版。ShoClip が動いていなければ、直し方を伝える。
    #[test]
    fn agents_without_a_handshake_learn_that_shoclip_is_away() {
        let root = tempfile::tempdir().unwrap();
        let meta = json!({"io.modelcontextprotocol/protocolVersion": "2026-07-28",
                          "io.modelcontextprotocol/clientCapabilities": {}});
        let answers = talk(
            root.path().join("a.sock"),
            &[
                json!({"jsonrpc": "2.0", "id": 1, "method": "server/discover",
                       "params": {"_meta": meta}}),
                json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
                       "params": {"_meta": meta, "name": SHOOT, "arguments": {}}}),
            ],
        );

        let versions = answers[0]["result"]["supportedVersions"]
            .as_array()
            .unwrap();
        assert!(versions.contains(&json!("2026-07-28")), "{versions:?}");
        assert_eq!(answers[1]["result"]["isError"], true);
        let text = answers[1]["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("open -a ShoClip"), "{text}");
    }
}
