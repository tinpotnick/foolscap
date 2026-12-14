//! Fetching, against a server of this test's own on this machine.

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;

/// Answers `/hop/N` by sending on to `/hop/N-1`, and `/hop/0` with a few bytes.
fn hops() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            let _ = reader.read_line(&mut first);
            let mut rest = String::new();
            while reader.read_line(&mut rest).is_ok_and(|n| n > 2) {
                rest.clear();
            }
            let left: u32 = first.split_whitespace().nth(1).and_then(|p| p.rsplit('/').next()).and_then(|n| n.parse().ok()).unwrap_or(0);
            let mut stream = stream;
            let reply = if left > 0 {
                format!("HTTP/1.1 302 Found\r\nLocation: /hop/{}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n", left - 1)
            } else {
                "HTTP/1.1 200 OK\r\nContent-Type: audio/mpeg\r\nContent-Length: 5\r\nConnection: close\r\n\r\nsound".to_string()
            };
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    base
}

#[test]
fn audio_sent_on_through_many_counting_services_still_arrives() {
    // Found in use: an episode whose address passed through six of them
    // would play but never download.
    let base = hops();
    let file = std::env::temp_dir().join(format!("foolscap-hops-{}.mp3", std::process::id()));
    let bytes = foolscap_core::net::download(&format!("{base}/hop/8"), &file, &mut |_, _| true).unwrap();
    assert_eq!(bytes, 5);
    assert_eq!(std::fs::read(&file).unwrap(), b"sound");
    let _ = std::fs::remove_file(&file);
    // A feed's own address may be sent on as often.
    assert!(foolscap_core::net::get(&format!("{base}/hop/8"), None, None).unwrap().is_some());
    // Something that only ever sends us on is given up on, and said so.
    let lost = foolscap_core::net::download(&format!("{base}/hop/40"), &file, &mut |_, _| true).unwrap_err();
    assert!(lost.0.starts_with("could not reach the site"), "{}", lost.0);
}
