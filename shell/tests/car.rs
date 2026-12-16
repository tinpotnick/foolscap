//! What a car's screen is given to choose from (SPEC.md §9.2b).

use foolscap_shell::Shell;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::Duration;

/// A podcast of four lessons and their audio, and a site with articles
/// only, served from this machine.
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
            } else if first.contains("words.xml") {
                let items: String = (1..=3)
                    .map(|n| format!("<item><title>Article {n}</title><guid>a{n}</guid><description>Words.</description></item>"))
                    .collect();
                ("application/rss+xml", format!("<rss version=\"2.0\"><channel><title>Words</title>{items}</channel></rss>"))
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

fn titles(list: &Value) -> Vec<&str> {
    list.as_array().unwrap().iter().map(|e| e["title"].as_str().unwrap()).collect()
}

#[test]
fn a_car_is_given_what_can_be_played_and_where_each_begins() {
    let dir = std::env::temp_dir().join(format!("foolscap-car-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let shell = Shell::open(&dir).unwrap();
    let base = serve();
    shell.call("follow", &json!({ "address": format!("{base}/feed.xml"), "shelf": "study" })).unwrap();
    shell.call("follow", &json!({ "address": format!("{base}/words.xml"), "shelf": "news" })).unwrap();

    // Nothing is written until it is asked for: only a phone has a car to tell.
    shell.round(Duration::from_secs(60));
    assert!(!dir.join("car.json").exists());
    shell.keep_for_car();
    let car: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("car.json")).unwrap()).unwrap();

    // Study is oldest first; a shelf with nothing to hear has no feeds to show.
    let study = car["shelves"].as_array().unwrap().iter().find(|s| s["id"] == "study").unwrap();
    assert_eq!(study["name"], "Study");
    assert_eq!(study["feeds"][0]["title"], "Lessons");
    assert_eq!(titles(&study["feeds"][0]["entries"]), ["Lesson 1", "Lesson 2", "Lesson 3", "Lesson 4"]);
    let news = car["shelves"].as_array().unwrap().iter().find(|s| s["id"] == "news").unwrap();
    assert_eq!(news["feeds"].as_array().unwrap().len(), 0);

    // Each carries what the player needs: the shelf's speed and skips,
    // and the file where it is on this device.
    let first = &study["feeds"][0]["entries"][0];
    assert_eq!(first["speed"], 0.8);
    assert_eq!(first["back"], 5000);
    assert_eq!(first["forward"], 10000);
    // A file's place, whatever the device writes its places like.
    assert!(std::path::Path::new(first["url"].as_str().unwrap()).is_absolute(), "downloaded, so played from its file: {first}");
    assert!(study["feeds"][0]["entries"][3]["url"].as_str().unwrap().starts_with("http"));
    assert_eq!(titles(&car["held"]), ["Lesson 1", "Lesson 2", "Lesson 3"]);
    // With nothing lined up, what is next is each feed's next.
    assert_eq!(titles(&car["next"]), ["Lesson 1"]);

    // Lesson 1 is heard; Lesson 2 is stopped a minute in. The car is told
    // after the next round: 2 is what is next, from where it stopped.
    let key = |n: usize| study["feeds"][0]["entries"][n]["key"].as_str().unwrap().to_string();
    shell.call("done", &json!({ "key": key(0) })).unwrap();
    shell.call("position", &json!({ "key": key(1), "seconds": 60.0 })).unwrap();
    shell.round(Duration::from_secs(60));
    let car: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("car.json")).unwrap()).unwrap();
    assert_eq!(titles(&car["next"]), ["Lesson 2"]);
    assert_eq!(car["next"][0]["position"], 60000);

    let _ = std::fs::remove_dir_all(&dir);
}
