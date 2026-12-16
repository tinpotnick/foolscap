//! Development only: serves the interface and the shell's commands to a
//! browser on this machine, so the interface can be worked on and tested
//! without building the app. It listens on the loopback address only and
//! must never ship.
//!
//!     cargo run -p foolscap-shell --example bridge -- <data dir> <ui dir> [port] [extra dir]
//!
//! Files in the extra folder are served under /extra/, so the screen tests
//! can follow sample feeds and play sample audio without the internet.

use foolscap_shell::Shell;
use serde_json::{json, Value as Json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;

struct Served {
    shell: Arc<Shell>,
    ui: PathBuf,
    extra: Option<PathBuf>,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: bridge <data dir> <ui dir> [port] [extra dir]");
        std::process::exit(2);
    }
    let port = args.get(3).map_or("7879", String::as_str);
    let shell = Arc::new(Shell::open(Path::new(&args[1])).expect("cannot open the store"));
    shell.start();
    shell.listen();
    let served = Arc::new(Served {
        shell,
        ui: PathBuf::from(&args[2]),
        extra: args.get(4).map(PathBuf::from),
    });
    let listener = TcpListener::bind(format!("127.0.0.1:{port}")).expect("cannot listen");
    eprintln!("Foolscap development bridge on http://127.0.0.1:{port}/");
    // A thread each: following a feed makes the shell fetch, sometimes from
    // this very bridge.
    for stream in listener.incoming().flatten() {
        let served = served.clone();
        std::thread::spawn(move || {
            let _ = serve(stream, &served);
        });
    }
}

fn serve(mut stream: TcpStream, served: &Served) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    let (mut length, mut range) = (0, None);
    loop {
        let mut line = String::new();
        reader.read_line(&mut line)?;
        if line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap_or(0);
            } else if name.eq_ignore_ascii_case("range") {
                range = Some(value.trim().to_string());
            }
        }
    }
    let mut parts = request.split_whitespace();
    let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or("/"));
    let path = path.split('?').next().unwrap_or("/");

    if method == "POST" && path == "/call" {
        let mut body = vec![0; length];
        reader.read_exact(&mut body)?;
        let request: Json = serde_json::from_slice(&body).unwrap_or(Json::Null);
        let reply = match served.shell.call(request["command"].as_str().unwrap_or(""), &request["args"]) {
            Ok(value) => json!({ "ok": value }),
            Err(message) => json!({ "error": message }),
        };
        return respond(&mut stream, "200 OK", "application/json", reply.to_string().as_bytes(), None);
    }

    let file = match path.strip_prefix("/extra/") {
        Some(name) => served.extra.as_ref().map(|dir| dir.join(name)),
        None => Some(served.ui.join(if path == "/" { "index.html" } else { &path[1..] })),
    };
    let Some(file) = file.filter(|f| !path.contains("..") && f.is_file()) else {
        return respond(&mut stream, "404 Not Found", "text/plain", b"not found", None);
    };
    let bytes = std::fs::read(&file)?;
    let kind = match file.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        Some("xml") => "application/xml",
        Some("wav") => "audio/wav",
        Some("mp3") => "audio/mpeg",
        Some("png") => "image/png",
        _ => "application/octet-stream",
    };
    // Players ask for part of a file when seeking.
    let wanted = range.as_deref().and_then(|r| r.strip_prefix("bytes=")).and_then(|r| {
        let (from, to) = r.split_once('-')?;
        let from: usize = from.parse().ok()?;
        let to: usize = to.parse().unwrap_or(bytes.len().saturating_sub(1)).min(bytes.len().saturating_sub(1));
        (from <= to).then_some((from, to))
    });
    match wanted {
        Some((from, to)) => {
            let header = format!("Content-Range: bytes {from}-{to}/{}\r\n", bytes.len());
            respond(&mut stream, "206 Partial Content", kind, &bytes[from..=to], Some(&header))
        }
        None => respond(&mut stream, "200 OK", kind, &bytes, None),
    }
}

fn respond(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8], extra: Option<&str>) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nCache-Control: no-store\r\n{}Connection: close\r\n\r\n",
        body.len(),
        extra.unwrap_or("")
    )?;
    stream.write_all(body)
}
