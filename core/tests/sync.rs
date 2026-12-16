//! Two devices meeting (SPEC.md §8.3), over a connection on this machine.

use foolscap_core::store::{Levels, Op};
use foolscap_core::sync::{self, Holder, Key, Met};
use foolscap_core::{Library, Result};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};

struct Device(Mutex<Library>, &'static str);

impl Holder for Device {
    fn who(&self) -> (String, String) {
        (self.0.lock().unwrap().store().device().to_string(), self.1.to_string())
    }
    fn levels(&self) -> Result<Levels> {
        self.0.lock().unwrap().store().levels()
    }
    fn beyond(&self, theirs: &Levels) -> Result<Vec<Op>> {
        self.0.lock().unwrap().store().ops_beyond(theirs)
    }
    fn take(&self, ops: Vec<Op>) -> Result<usize> {
        self.0.lock().unwrap().store_mut().receive(ops)
    }
}

fn device(name: &'static str) -> Arc<Device> {
    Arc::new(Device(Mutex::new(Library::in_memory().unwrap()), name))
}

/// The phone calls the computer. Gives what each made of it.
fn meet(phone: &Arc<Device>, phone_key: Key, computer: &Arc<Device>, computer_key: Key) -> (Result<Met>, Result<Met>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = listener.local_addr().unwrap();
    let computer = computer.clone();
    let answering = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        sync::answer(&mut stream, &computer_key, &*computer)
    });
    let mut stream = TcpStream::connect(at).unwrap();
    let called = sync::call(&mut stream, &phone_key, &**phone);
    drop(stream);
    (called, answering.join().unwrap())
}

fn followed(d: &Device) -> Vec<String> {
    let mut out: Vec<_> = d.0.lock().unwrap().feeds().unwrap().into_iter().map(|f| f.address).collect();
    out.sort();
    out
}

#[test]
fn two_devices_that_meet_end_up_holding_the_same() {
    let key = sync::new_key();
    let (phone, computer) = (device("Phone"), device("Desk"));
    phone.0.lock().unwrap().subscribe("https://example.org/a.xml", "news").unwrap();
    computer.0.lock().unwrap().subscribe("https://example.org/b.xml", "keep").unwrap();
    computer.0.lock().unwrap().set_shelf("study", "speed", "0.7").unwrap();

    let (called, answered) = meet(&phone, key, &computer, key);
    let (called, answered) = (called.unwrap(), answered.unwrap());
    assert_eq!(called.name, "Desk");
    assert_eq!(answered.name, "Phone");
    assert_eq!((called.taken, called.given), (answered.given, answered.taken));
    assert!(called.taken > 0 && called.given > 0);
    let both = ["https://example.org/a.xml", "https://example.org/b.xml"];
    assert_eq!(followed(&phone), both);
    assert_eq!(followed(&computer), both);
    assert_eq!(phone.0.lock().unwrap().shelf("study").unwrap().speed, 0.7);
    assert_eq!(phone.levels().unwrap(), computer.levels().unwrap());

    // Meeting again with nothing new passes nothing.
    let (again, _) = meet(&phone, key, &computer, key);
    let again = again.unwrap();
    assert_eq!((again.taken, again.given), (0, 0));

    // A change on one is on the other after the next meeting, and only that.
    phone.0.lock().unwrap().set_shelf("news", "speed", "1.5").unwrap();
    let (next, _) = meet(&phone, key, &computer, key);
    assert_eq!(next.unwrap().given, 1);
    assert_eq!(computer.0.lock().unwrap().shelf("news").unwrap().speed, 1.5);
}

#[test]
fn a_device_without_the_key_is_told_nothing_and_changes_nothing() {
    let (stranger, computer) = (device("Stranger"), device("Desk"));
    stranger.0.lock().unwrap().subscribe("https://example.org/theirs.xml", "news").unwrap();
    computer.0.lock().unwrap().subscribe("https://example.org/mine.xml", "keep").unwrap();
    let before = computer.levels().unwrap();

    let (called, answered) = meet(&stranger, sync::new_key(), &computer, sync::new_key());
    assert!(called.is_err());
    assert!(answered.unwrap_err().0.contains("not one of yours"));
    assert_eq!(computer.levels().unwrap(), before);
    assert_eq!(followed(&stranger), ["https://example.org/theirs.xml"]);
}

/// A caller that knows the key's public name but not the key: it gets
/// past the door and no further.
#[test]
fn knowing_the_name_of_the_key_is_not_holding_it() {
    let key = sync::new_key();
    let computer = device("Desk");
    computer.0.lock().unwrap().subscribe("https://example.org/mine.xml", "keep").unwrap();
    let before = computer.levels().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let at = listener.local_addr().unwrap();
    let desk = computer.clone();
    let answering = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        sync::answer(&mut stream, &key, &*desk)
    });
    let mut stream = TcpStream::connect(at).unwrap();
    stream.write_all(b"FOOLSCAP\x00\x01").unwrap();
    let hello = [sync::name_of(&key).as_bytes(), &[7u8; 16][..]].concat();
    stream.write_all(&(hello.len() as u32).to_be_bytes()).unwrap();
    stream.write_all(&hello).unwrap();
    let mut answer = [0u8; 20];
    stream.read_exact(&mut answer).unwrap();
    // It has no key to seal a message with, so it sends one that is not.
    let junk = br#"{"say":"hello","device":"x","name":"x","levels":{}}"#;
    stream.write_all(&(junk.len() as u32).to_be_bytes()).unwrap();
    stream.write_all(junk).unwrap();
    let mut rest = Vec::new();
    let _ = stream.read_to_end(&mut rest);
    assert!(rest.is_empty(), "nothing is said to it");
    assert!(answering.join().unwrap().unwrap_err().0.contains("same key"));
    assert_eq!(computer.levels().unwrap(), before);
}
