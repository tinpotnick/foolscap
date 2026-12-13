//! State as numbered changes: two devices holding the same changes agree,
//! whatever order the changes arrived in.

use foolscap_core::store::{Body, Levels, Store};
use serde_json::json;

fn set(store: &mut Store, thing: &str, field: &str, value: serde_json::Value) {
    store.set(thing, field, value).unwrap();
}

/// Send each what the other lacks, as two devices meeting would.
fn meet(a: &mut Store, b: &mut Store) {
    let to_b = a.ops_beyond(&b.levels().unwrap()).unwrap();
    let to_a = b.ops_beyond(&a.levels().unwrap()).unwrap();
    b.receive(to_b).unwrap();
    a.receive(to_a).unwrap();
}

#[test]
fn each_device_has_its_own_id_and_keeps_it() {
    let dir = std::env::temp_dir().join(format!("foolscap-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("id.db");
    let _ = std::fs::remove_file(&path);
    let first = Store::open(&path).unwrap().device().to_string();
    assert_eq!(Store::open(&path).unwrap().device(), first);
    assert_ne!(Store::in_memory().unwrap().device(), first);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_later_write_wins_on_both_devices() {
    let (mut phone, mut laptop) = (Store::in_memory().unwrap(), Store::in_memory().unwrap());
    set(&mut phone, "shelf/study", "speed", json!(0.8));
    meet(&mut phone, &mut laptop);
    assert_eq!(laptop.get("shelf/study", "speed").unwrap(), Some(json!(0.8)));

    // The laptop changes it having seen the phone's value: plainly later.
    set(&mut laptop, "shelf/study", "speed", json!(0.7));
    meet(&mut phone, &mut laptop);
    assert_eq!(phone.get("shelf/study", "speed").unwrap(), Some(json!(0.7)));
    assert_eq!(laptop.get("shelf/study", "speed").unwrap(), Some(json!(0.7)));
}

#[test]
fn changes_made_apart_settle_the_same_way_on_both() {
    let (mut phone, mut laptop) = (Store::in_memory().unwrap(), Store::in_memory().unwrap());
    // Neither has seen the other's.
    set(&mut phone, "entry/abc", "position", json!(120.0));
    set(&mut laptop, "entry/abc", "position", json!(300.0));
    set(&mut laptop, "feed/f1", "shelf", json!("keep"));
    meet(&mut phone, &mut laptop);
    let on_phone = phone.get("entry/abc", "position").unwrap();
    assert_eq!(on_phone, laptop.get("entry/abc", "position").unwrap());
    assert!(on_phone == Some(json!(120.0)) || on_phone == Some(json!(300.0)));
    assert_eq!(phone.get("feed/f1", "shelf").unwrap(), Some(json!("keep")));
    assert_eq!(phone.levels().unwrap(), laptop.levels().unwrap());
}

#[test]
fn order_of_arrival_does_not_matter() {
    let mut author = Store::in_memory().unwrap();
    set(&mut author, "feed/f1", "shelf", json!("news"));
    set(&mut author, "feed/f1", "shelf", json!("keep"));
    set(&mut author, "feed/f1", "shelf", json!("study"));
    author.record(Body::Heard { entry: "abc".into() }).unwrap();
    let ops = author.ops_beyond(&Levels::new()).unwrap();
    assert_eq!(ops.len(), 4);

    // Backwards, and one at a time: each waits for the ones before it.
    let mut other = Store::in_memory().unwrap();
    assert_eq!(other.receive(vec![ops[3].clone()]).unwrap(), 0);
    assert_eq!(other.receive(vec![ops[2].clone()]).unwrap(), 0);
    assert_eq!(other.receive(vec![ops[1].clone()]).unwrap(), 0);
    assert_eq!(other.get("feed/f1", "shelf").unwrap(), None, "nothing applied out of turn");
    assert_eq!(other.receive(vec![ops[0].clone()]).unwrap(), 4, "the first releases the rest");
    assert_eq!(other.get("feed/f1", "shelf").unwrap(), Some(json!("study")));
    assert_eq!(other.heard("abc").unwrap().0, 1);
    assert_eq!(other.levels().unwrap(), author.levels().unwrap());
}

#[test]
fn receiving_the_same_changes_twice_changes_nothing() {
    let (mut phone, mut laptop) = (Store::in_memory().unwrap(), Store::in_memory().unwrap());
    phone.record(Body::Heard { entry: "abc".into() }).unwrap();
    let ops = phone.ops_beyond(&Levels::new()).unwrap();
    assert_eq!(laptop.receive(ops.clone()).unwrap(), 1);
    assert_eq!(laptop.receive(ops).unwrap(), 0);
    assert_eq!(laptop.heard("abc").unwrap().0, 1);
}

#[test]
fn every_time_heard_counts_whichever_device_it_was_on() {
    let (mut phone, mut laptop) = (Store::in_memory().unwrap(), Store::in_memory().unwrap());
    phone.record(Body::Heard { entry: "lesson".into() }).unwrap();
    phone.record(Body::Heard { entry: "lesson".into() }).unwrap();
    laptop.record(Body::Heard { entry: "lesson".into() }).unwrap();
    meet(&mut phone, &mut laptop);
    assert_eq!(phone.heard("lesson").unwrap().0, 3);
    assert_eq!(laptop.heard("lesson").unwrap().0, 3);
    assert_eq!(phone.get("entry/lesson", "done").unwrap(), Some(json!(true)));
}

#[test]
fn a_third_device_catches_up_through_the_second() {
    let mut phone = Store::in_memory().unwrap();
    let mut laptop = Store::in_memory().unwrap();
    let mut tablet = Store::in_memory().unwrap();
    set(&mut phone, "feed/f1", "shelf", json!("keep"));
    meet(&mut phone, &mut laptop);
    meet(&mut laptop, &mut tablet);
    assert_eq!(tablet.get("feed/f1", "shelf").unwrap(), Some(json!("keep")));
    // And the tablet's next change is later than what it was passed.
    set(&mut tablet, "feed/f1", "shelf", json!("news"));
    meet(&mut tablet, &mut phone);
    assert_eq!(phone.get("feed/f1", "shelf").unwrap(), Some(json!("news")));
}

#[test]
fn setting_what_is_already_so_records_nothing() {
    let mut store = Store::in_memory().unwrap();
    set(&mut store, "shelf/study", "speed", json!(0.8));
    set(&mut store, "shelf/study", "speed", json!(0.8));
    assert_eq!(store.ops_beyond(&Levels::new()).unwrap().len(), 1);
}
