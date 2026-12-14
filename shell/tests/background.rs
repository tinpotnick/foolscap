//! One round with the app closed, and downloads waiting for wi-fi
//! (SPEC.md §9.4).

use foolscap_shell::Shell;
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::Duration;

/// A podcast of four episodes, and their audio, served from this machine.
fn serve() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let root = base.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            let _ = reader.read_line(&mut first);
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                line.clear();
            }
            let (kind, body) = if first.contains(".mp3") {
                ("audio/mpeg", "sound".repeat(100))
            } else {
                let items: String = (1..=4)
                    .map(|n| format!("<item><title>Lesson {n}</title><guid>{n}</guid><pubDate>0{n} Dec 2026 10:00:00 GMT</pubDate><enclosure url=\"{root}/{n}.mp3\" type=\"audio/mpeg\" length=\"500\"/></item>"))
                    .collect();
                ("application/rss+xml", format!("<rss version=\"2.0\"><channel><title>Lessons</title>{items}</channel></rss>"))
            };
            let mut stream = stream;
            let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
    base
}

#[test]
fn a_round_downloads_with_no_window_and_waits_for_wifi_on_mobile_data() {
    let dir = std::env::temp_dir().join(format!("foolscap-background-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let held = || std::fs::read_dir(dir.join("downloads")).unwrap().count();
    let long = Duration::from_secs(60);
    // Never started: only what a round does is done.
    let shell = Shell::open(&dir).unwrap();
    shell.call("follow", &json!({ "address": format!("{}/feed.xml", serve()), "shelf": "study" })).unwrap();

    // On mobile data the shelf's own downloads wait, and it is said.
    shell.connection(true);
    shell.round(long);
    assert_eq!(held(), 0);
    assert_eq!(shell.call("status", &json!({})).unwrap()["forWifi"], true);
    assert_eq!(shell.call("device", &json!({})).unwrap()["metered"], true);

    // One asked for by hand comes all the same.
    let list = shell.call("entries", &json!({ "shelf": "study" })).unwrap();
    let key = list["entries"][0]["key"].as_str().unwrap().to_string();
    shell.call("download", &json!({ "key": key })).unwrap();
    shell.round(long);
    assert_eq!(held(), 1);

    // A round given no time begins nothing, and holds nothing against what waits.
    shell.connection(false);
    shell.round(Duration::ZERO);
    assert_eq!(held(), 1);

    // On wi-fi the rest arrive: Study keeps the next three.
    shell.round(long);
    assert_eq!(held(), 3);
    assert_eq!(shell.call("status", &json!({})).unwrap()["forWifi"], false);

    let _ = std::fs::remove_dir_all(&dir);
}
