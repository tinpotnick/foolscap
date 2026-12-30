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

/// One episode, whose sound is at `/1.mp3`. While `page` is set that
/// address gives a web page: said to be one if `honest`, else said to be
/// sound.
fn serve_a_page(page: std::sync::Arc<std::sync::atomic::AtomicBool>, honest: bool) -> String {
    use std::sync::atomic::Ordering;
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
            let (kind, body) = if !first.contains(".mp3") {
                ("application/rss+xml", format!("<rss version=\"2.0\"><channel><title>Lessons</title><item><title>Lesson 1</title><guid>1</guid><pubDate>01 Dec 2026 10:00:00 GMT</pubDate><enclosure url=\"{root}/1.mp3\" type=\"audio/mpeg\" length=\"500\"/></item></channel></rss>"))
            } else if page.load(Ordering::SeqCst) {
                (if honest { "text/html; charset=utf-8" } else { "audio/mpeg" }, "\n<!DOCTYPE html><html><body>A player</body></html>".to_string())
            } else {
                ("audio/mpeg", "sound".repeat(100))
            };
            let mut stream = stream;
            let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
    base
}

#[test]
fn a_web_page_is_not_kept_as_an_episodes_sound() {
    use std::sync::atomic::AtomicBool;
    let dir = std::env::temp_dir().join(format!("foolscap-page-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let files = || std::fs::read_dir(dir.join("downloads")).map(|d| d.flatten().map(|f| f.path()).collect::<Vec<_>>()).unwrap_or_default();
    let long = Duration::from_secs(60);
    let page = std::sync::Arc::new(AtomicBool::new(true));
    let shell = Shell::open(&dir).unwrap();
    shell.call("follow", &json!({ "address": format!("{}/feed.xml", serve_a_page(page.clone(), true)), "shelf": "study" })).unwrap();
    shell.round(long);
    assert!(files().is_empty(), "a page, said to be one, is not kept");
    let list = shell.call("entries", &json!({ "shelf": "study" })).unwrap();
    assert_eq!(list["entries"][0]["downloaded"], false);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_page_already_kept_as_sound_is_removed_and_the_sound_fetched_in_its_place() {
    // Found in use: episodes "downloaded" as the web page that plays them.
    use std::sync::atomic::{AtomicBool, Ordering};
    let dir = std::env::temp_dir().join(format!("foolscap-kept-page-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let kept = || {
        let files: Vec<_> = std::fs::read_dir(dir.join("downloads")).unwrap().flatten().collect();
        assert_eq!(files.len(), 1);
        std::fs::read_to_string(files[0].path()).unwrap()
    };
    let long = Duration::from_secs(60);
    let page = std::sync::Arc::new(AtomicBool::new(true));
    {
        let shell = Shell::open(&dir).unwrap();
        shell.call("follow", &json!({ "address": format!("{}/feed.xml", serve_a_page(page.clone(), false)), "shelf": "study" })).unwrap();
        shell.round(long);
        assert!(kept().contains("A player"), "the site called it sound, and it was kept");
    }
    // The app is run again, and the sound is now where the feed says.
    page.store(false, Ordering::SeqCst);
    let shell = Shell::open(&dir).unwrap();
    shell.round(long);
    assert!(kept().starts_with("sound"));
    let _ = std::fs::remove_dir_all(&dir);
}
