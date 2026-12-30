//! アプリの窓を、ブラウザーで開くサーバー。Tauri の受け渡しの代わりに HTTP を使う。

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use serde_json::{Value, json};
use shoclip_core::language::Language;
use shoclip_e2e::Fake;
use shoclip_service::{Request, Service};

/// アプリと同じ CSP で動かすために読む。
const CONFIG: &str = include_str!("../../../apps/desktop/src-tauri/tauri.conf.json");
/// これより長い頼みごとはない。
const LONGEST: u64 = 64 * 1024;

struct App {
    fake: Arc<Fake>,
    service: Service,
    dist: PathBuf,
    token: String,
    host: String,
    csp: String,
}

fn main() -> io::Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let option = |name: &str| {
        let at = args.iter().position(|arg| arg == name)?;
        args.get(at + 1).cloned()
    };
    let port = option("--port").unwrap_or_else(|| "0".into());
    let listener = TcpListener::bind(format!("127.0.0.1:{port}"))?;
    let root = tempfile::tempdir()?;
    let fake = Fake::new(root.path())?;
    fake.state().language = Language::of(&option("--language").unwrap_or_default());
    let config: Value = serde_json::from_str(CONFIG)?;
    let csp = &config["app"]["security"]["csp"];
    let app = Arc::new(App {
        csp: csp.as_str().unwrap_or_default().into(),
        service: fake.service()?,
        fake,
        dist: PathBuf::from(option("--dist").unwrap_or_else(|| "apps/desktop/dist".into()))
            .canonicalize()?,
        token: token()?,
        host: listener.local_addr()?.to_string(),
    });
    let url = format!("http://{}/", app.host);
    println!("{}", json!({"url": url, "token": app.token}));

    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let app = app.clone();
            thread::spawn(move || drop(app.serve(&stream)));
        }
    });
    // 起動した側が終わったら、一時フォルダを片付けて終わる。
    io::copy(&mut io::stdin(), &mut io::sink())?;
    Ok(())
}

/// ほかのプログラムやページから操作させないための合言葉。
fn token() -> io::Result<String> {
    let mut bytes = [0; 16];
    fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[derive(Default)]
struct Call {
    method: String,
    path: String,
    host: String,
    token: String,
    body: Vec<u8>,
}

fn read(stream: &TcpStream) -> io::Result<Call> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut words = line.split(' ').map(str::to_owned);
    let mut call = Call {
        method: words.next().unwrap_or_default(),
        path: words.next().unwrap_or_default(),
        ..Call::default()
    };
    let mut length = 0;
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 || line == "\r\n" {
            break;
        }
        let (name, value) = line.split_once(':').unwrap_or_default();
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            "host" => call.host = value.into(),
            "x-token" => call.token = value.into(),
            "content-length" => length = value.parse().unwrap_or(0),
            _ => {}
        }
    }
    reader
        .take(length.min(LONGEST))
        .read_to_end(&mut call.body)?;
    Ok(call)
}

impl App {
    fn serve(&self, stream: &TcpStream) -> io::Result<()> {
        let call = read(stream)?;
        if call.host != self.host {
            return self.respond(stream, 403, "text/plain", b"");
        }
        if call.method == "GET" {
            return self.file(stream, &call.path);
        }
        if call.token != self.token {
            return self.respond(stream, 403, "text/plain", b"");
        }
        let body: Value = serde_json::from_slice(&call.body).unwrap_or_default();
        let reply = match call.path.as_str() {
            "/call" => {
                match serde_json::from_value::<Request>(body).map(|one| self.service.handle(one)) {
                    Ok(Ok(value)) => json!({"ok": value}),
                    Ok(Err(refusal)) => json!({"error": refusal}),
                    Err(error) => json!({"error": error.to_string()}),
                }
            }
            "/control" => self.control(&body),
            _ => return self.respond(stream, 404, "text/plain", b""),
        };
        self.respond(
            stream,
            200,
            "application/json",
            reply.to_string().as_bytes(),
        )
    }

    fn file(&self, stream: &TcpStream, path: &str) -> io::Result<()> {
        // ブラウザーが自動で取りに来る。アプリの画面にはない。
        if path == "/favicon.ico" {
            return self.respond(stream, 204, "text/plain", b"");
        }
        let name = path.trim_start_matches('/');
        let file = self
            .dist
            .join(if name.is_empty() { "index.html" } else { name });
        match file.canonicalize() {
            Ok(file) if file.starts_with(&self.dist) => {
                self.respond(stream, 200, kind(&file), &fs::read(file)?)
            }
            _ => self.respond(stream, 404, "text/plain", b""),
        }
    }

    /// 外で起きることを決めて、起きたことを返す。
    fn control(&self, body: &Value) -> Value {
        let mut state = self.fake.state();
        let text = |name: &str| body[name].as_str().map(str::to_owned);
        if let Some(folder) = text("picked") {
            state.picked = Some(self.fake.root.join(folder));
        }
        state.taken.extend(text("taken"));
        if let Some(freed) = text("freed") {
            state.system_keys.remove(&freed);
        }
        if let Some(refuses) = body["refusesLogin"].as_bool() {
            state.refuses_login = refuses;
        }
        if let Some(refuses) = body["refusesTerminal"].as_bool() {
            state.refuses_terminal = refuses;
        }
        if body["offer"].is_string() {
            state.offer = text("offer");
        }
        if let Some(is_offline) = body["isOffline"].as_bool() {
            state.is_offline = is_offline;
        }
        if let Some(is_busy) = body["isBusy"].as_bool() {
            state.is_busy = is_busy;
        }
        json!({
            "shortcuts": state.shortcuts,
            "opensAtLogin": state.opens_at_login,
            "appearance": state.appearance,
            "asked": state.asked,
            "reopened": state.reopened,
            "closed": state.closed,
            "showedTutorial": state.showed_tutorial,
            "closedTutorial": state.closed_tutorial,
            "installed": state.installed,
            "opened": state.opened,
            "servesAgents": state.serves_agents,
            "copied": state.copied,
            "ran": state.ran,
        })
    }

    fn respond(
        &self,
        mut stream: &TcpStream,
        status: u16,
        kind: &str,
        body: &[u8],
    ) -> io::Result<()> {
        let head = format!(
            "HTTP/1.1 {status} \r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Content-Security-Policy: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
            body.len(),
            self.csp,
        );
        stream.write_all(head.as_bytes())?;
        stream.write_all(body)
    }
}

fn kind(path: &Path) -> &'static str {
    match path.extension().and_then(|kind| kind.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}
