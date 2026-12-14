//! No connection is not a feed's fault (SPEC.md §9.4).

use foolscap_shell::Shell;
use serde_json::json;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// A feed served from this machine until told to stop.
fn serve(title: &'static str) -> (String, Arc<AtomicBool>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = format!("http://{}/feed.xml", listener.local_addr().unwrap());
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    std::thread::spawn(move || {
        while !stopped.load(Ordering::SeqCst) {
            let Ok((stream, _)) = listener.accept() else {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            };
            stream.set_nonblocking(false).unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 2) {
                line.clear();
            }
            let body = format!("<rss version=\"2.0\"><channel><title>{title}</title><item><title>One</title><guid>1</guid></item></channel></rss>");
            let mut stream = stream;
            let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/rss+xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        }
    });
    (address, stop)
}

fn problems(shell: &Shell) -> Vec<(String, bool)> {
    let overview = shell.call("overview", &json!({})).unwrap();
    let mut found = Vec::new();
    for shelf in overview["shelves"].as_array().unwrap() {
        for feed in shelf["feeds"].as_array().unwrap() {
            found.push((feed["title"].as_str().unwrap().to_string(), !feed["problem"].is_null()));
        }
    }
    found.sort();
    found
}

#[test]
fn a_round_that_reaches_nothing_is_no_connection() {
    std::env::set_var("FOOLSCAP_TICK_MS", "40");
    let dir = std::env::temp_dir().join(format!("foolscap-dark-{}-a", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let shell = Arc::new(Shell::open(&dir).unwrap());
    let (here, stop_here) = serve("Here");
    let (gone, stop_gone) = serve("Gone");
    shell.call("follow", &json!({ "address": here, "shelf": "news" })).unwrap();
    shell.call("follow", &json!({ "address": gone, "shelf": "news" })).unwrap();
    assert_eq!(problems(&shell), [("Gone".to_string(), false), ("Here".to_string(), false)]);

    // Both out of reach, as on a phone asleep: looked for again and again,
    // and nothing is noted against either.
    stop_here.store(true, Ordering::SeqCst);
    stop_gone.store(true, Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(60));
    shell.call("device_set", &json!({ "setting": "fetch-every", "value": "0.002" })).unwrap();
    shell.start();
    std::thread::sleep(Duration::from_millis(900));
    assert_eq!(problems(&shell), [("Gone".to_string(), false), ("Here".to_string(), false)]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_round_that_reaches_some_notes_the_failure_against_the_rest() {
    std::env::set_var("FOOLSCAP_TICK_MS", "40");
    let dir = std::env::temp_dir().join(format!("foolscap-dark-{}-b", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let shell = Arc::new(Shell::open(&dir).unwrap());
    let (here, _stop_here) = serve("Here");
    let (gone, stop_gone) = serve("Gone");
    shell.call("follow", &json!({ "address": here, "shelf": "news" })).unwrap();
    shell.call("follow", &json!({ "address": gone, "shelf": "news" })).unwrap();
    // One answers and the other cannot be reached: that is the feed's own trouble.
    stop_gone.store(true, Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(60));
    shell.call("device_set", &json!({ "setting": "fetch-every", "value": "0.002" })).unwrap();
    shell.start();
    std::thread::sleep(Duration::from_millis(900));
    assert_eq!(problems(&shell), [("Gone".to_string(), true), ("Here".to_string(), false)]);
    let _ = std::fs::remove_dir_all(&dir);
}
