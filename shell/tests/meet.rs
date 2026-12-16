//! A person's devices keeping in step (SPEC.md §8): pairing by a code,
//! and meeting. Both devices are on this machine.

use foolscap_shell::Shell;
use serde_json::{json, Value};
use std::sync::Arc;

fn device(name: &str) -> (Arc<Shell>, std::path::PathBuf) {
    // Tests stay on this machine: nothing is asked of the network around it.
    std::env::set_var("FOOLSCAP_STAY_HOME", "1");
    let dir = std::env::temp_dir().join(format!("foolscap-meet-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    (Arc::new(Shell::open(&dir).unwrap()), dir)
}

fn followed(shell: &Shell) -> Vec<String> {
    let mut out: Vec<String> = shell.call("overview", &json!({})).unwrap()["shelves"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|s| s["feeds"].as_array().unwrap().clone())
        .map(|f| f["address"].as_str().unwrap().to_string())
        .collect();
    out.sort();
    out
}

/// Follow without fetching: the address is one nobody answers at.
fn follow(shell: &Shell, address: &str, shelf: &str) {
    let text = format!("<opml version=\"2.0\"><body><outline type=\"rss\" text=\"A feed\" xmlUrl=\"{address}\"/></body></opml>");
    shell.call("bring_in", &json!({ "text": text, "shelf": shelf })).unwrap();
}

/// The code as shown, pointed at this machine: tests do not leave it.
fn local(link: &str) -> String {
    let (before, after) = link.split_once("&a=").unwrap();
    format!("{before}&a=127.0.0.1&{}", after.split_once('&').unwrap().1)
}

#[test]
fn a_phone_reads_a_computers_code_and_they_keep_in_step() {
    let (desk, desk_dir) = device("desk");
    let (phone, phone_dir) = device("phone");
    // Addresses nobody answers at: nothing is fetched in this test.
    desk.call("device_set", &json!({ "setting": "fetch-every", "value": "0" })).unwrap();
    phone.call("device_set", &json!({ "setting": "fetch-every", "value": "0" })).unwrap();
    follow(&desk, "http://127.0.0.1:9/desk.xml", "keep");
    follow(&phone, "http://127.0.0.1:9/phone.xml", "news");

    // Until it may listen, a device cannot show a code; a phone never can.
    assert!(phone.call("pair_show", &json!({})).unwrap_err().contains("Show the code on a computer"));
    assert_eq!(desk.call("devices", &json!({})).unwrap()["paired"], false);
    assert!(desk.call("devices", &json!({})).unwrap()["listening"].is_null(), "nothing listens before there is a key");

    desk.listen();
    let shown = match desk.call("pair_show", &json!({})) {
        Ok(shown) => shown,
        // A machine with no network at all cannot show a code, and says so.
        Err(why) => {
            assert!(why.contains("not on a network"), "{why}");
            return;
        }
    };
    let link = shown["link"].as_str().unwrap();
    assert!(link.starts_with("foolscap://pair?k="));
    assert!(shown["rows"].as_array().unwrap().len() > 20, "a code to point a camera at");
    // Shown again it is the same code: the key is made once.
    assert_eq!(desk.call("pair_show", &json!({})).unwrap()["link"], shown["link"]);

    let joined = phone.call("pair_join", &json!({ "link": local(link) })).unwrap();
    assert_eq!(joined["name"], shown["name"]);
    let both = ["http://127.0.0.1:9/desk.xml", "http://127.0.0.1:9/phone.xml"];
    assert_eq!(followed(&phone), both);
    assert_eq!(followed(&desk), both);

    // Each knows the other by name and when they last met.
    let at_phone = phone.call("devices", &json!({})).unwrap();
    assert_eq!(at_phone["paired"], true);
    assert_eq!(at_phone["peers"][0]["name"], shown["name"]);
    assert!(at_phone["peers"][0]["met"].as_i64().unwrap() > 0);
    assert!(at_phone["peers"][0]["problem"].is_null());
    let at_desk = desk.call("devices", &json!({})).unwrap();
    assert_eq!(at_desk["peers"].as_array().unwrap().len(), 1);

    // Something changed on the phone reaches the computer when next they meet.
    phone.call("shelf_set", &json!({ "shelf": "study", "setting": "speed", "value": "0.6" })).unwrap();
    assert_eq!(phone.call("meet_now", &json!({})).unwrap()["met"], 1);
    let study = desk.call("overview", &json!({})).unwrap()["shelves"].as_array().unwrap().iter().find(|s| s["id"] == "study").unwrap().clone();
    assert_eq!(study["settings"]["speed"].to_string().trim_matches('"'), "0.6");

    // A change on the phone is sent soon after, without being asked:
    // the round that follows a change calls, where a quiet one waits.
    let device_id = at_phone["peers"][0]["device"].as_str().unwrap().to_string();
    assert_eq!(phone.call("meet_now", &json!({ "device": device_id })).unwrap()["met"], 1);
    assert_eq!(phone.call("meet_now", &json!({ "device": "nobody" })).unwrap()["met"], 0);

    // Removed on the computer: the phone is turned away, and told why.
    let phone_id = at_desk["peers"][0]["device"].as_str().unwrap().to_string();
    desk.call("peer_remove", &json!({ "device": phone_id })).unwrap();
    assert_eq!(desk.call("devices", &json!({})).unwrap()["peers"].as_array().unwrap().len(), 0);
    let why = phone.call("meet_now", &json!({})).unwrap_err();
    assert!(why.contains("It was removed on"), "{why}");
    // The old code does not let it back in; a new one does.
    assert!(phone.call("pair_join", &json!({ "link": local(link) })).is_err());
    let fresh = desk.call("pair_show", &json!({})).unwrap()["link"].as_str().unwrap().to_string();
    assert_ne!(fresh, link);
    phone.call("pair_join", &json!({ "link": local(&fresh) })).unwrap();
    assert_eq!(desk.call("devices", &json!({})).unwrap()["peers"].as_array().unwrap().len(), 1);

    // The computer removed on the phone, the only device it had: the phone
    // holds what it had, forgets the key, and calls nobody.
    let desk_id = phone.call("devices", &json!({})).unwrap()["peers"][0]["device"].as_str().unwrap().to_string();
    phone.call("peer_remove", &json!({ "device": desk_id })).unwrap();
    assert_eq!(phone.call("devices", &json!({})).unwrap()["paired"], false);
    assert!(phone.call("meet_now", &json!({})).is_err());
    assert_eq!(followed(&phone), both);

    let _ = std::fs::remove_dir_all(desk_dir);
    let _ = std::fs::remove_dir_all(phone_dir);
}

#[test]
fn a_code_that_reaches_nobody_changes_nothing_and_a_wrong_one_is_refused() {
    let (phone, dir) = device("alone");
    let says = |link: &str| phone.call("pair_join", &json!({ "link": link })).unwrap_err();
    assert!(says("https://example.org/feed.xml").contains("not a Foolscap pairing code"));
    assert!(says("foolscap://pair?k=abc&a=127.0.0.1&p=1&d=x").contains("not a Foolscap pairing code"));
    // A good code for a computer that is not there.
    let key = "ab".repeat(32);
    let why = says(&format!("foolscap://pair?k={key}&a=127.0.0.1&p=9&d=0123456789abcdef&n=Desk%20upstairs"));
    assert!(why.starts_with("Desk upstairs was not reached, so nothing was changed."), "{why}");
    let after: Value = phone.call("devices", &json!({})).unwrap();
    assert_eq!(after["paired"], false);
    assert_eq!(after["peers"].as_array().unwrap().len(), 0);
    let _ = std::fs::remove_dir_all(dir);
}
