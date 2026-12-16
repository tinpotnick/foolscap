//! A backup, and bringing one in (SPEC.md §8.6).

use foolscap_core::{backup, Library};

fn followed(library: &Library) -> Vec<(String, String)> {
    let mut out: Vec<_> = library.feeds().unwrap().into_iter().map(|f| (f.address, f.shelf)).collect();
    out.sort();
    out
}

#[test]
fn a_backup_brought_in_on_a_new_device_gives_what_was_there() {
    let mut old = Library::in_memory().unwrap();
    let shelf = old.add_shelf("Fiction").unwrap();
    old.subscribe("https://example.org/a.xml", &shelf.id).unwrap();
    old.subscribe("https://example.org/b.xml", "study").unwrap();
    old.set_shelf("study", "speed", "0.7").unwrap();
    let text = backup::write(&old).unwrap();

    let mut new = Library::in_memory().unwrap();
    let taken = backup::read(&mut new, &text).unwrap();
    assert!(taken.changes > 0);
    assert_eq!(taken.held, 0);
    assert_eq!(taken.feeds.len(), 2);
    assert_eq!(followed(&new), followed(&old));
    assert_eq!(new.shelf("Fiction").unwrap().id, shelf.id);
    assert_eq!(new.shelf("study").unwrap().speed, 0.7);

    // Twice is the same as once.
    let again = backup::read(&mut new, &text).unwrap();
    assert_eq!((again.changes, again.feeds.len()), (0, 0));
    assert_eq!(again.held, taken.changes);
}

#[test]
fn a_backup_adds_to_what_is_here_and_takes_nothing_away() {
    let mut old = Library::in_memory().unwrap();
    old.subscribe("https://example.org/a.xml", "news").unwrap();
    let text = backup::write(&old).unwrap();

    // This device has gone its own way since.
    let mut here = Library::in_memory().unwrap();
    here.subscribe("https://example.org/c.xml", "keep").unwrap();
    here.set_shelf("news", "speed", "1.5").unwrap();
    backup::read(&mut here, &text).unwrap();
    let addresses: Vec<String> = followed(&here).into_iter().map(|(a, _)| a).collect();
    assert_eq!(addresses, ["https://example.org/a.xml", "https://example.org/c.xml"]);
    assert_eq!(here.shelf("news").unwrap().speed, 1.5);

    // And what this device makes next is still its own, and still counts.
    here.subscribe("https://example.org/d.xml", "news").unwrap();
    assert_eq!(followed(&here).len(), 3);
}

#[test]
fn a_file_that_is_not_a_backup_changes_nothing_and_says_so() {
    let mut here = Library::in_memory().unwrap();
    here.subscribe("https://example.org/a.xml", "news").unwrap();
    let good = backup::write(&here).unwrap();
    let before = here.store().levels().unwrap();

    let says = |library: &mut Library, text: &str| backup::read(library, text).unwrap_err().0;
    assert!(says(&mut here, "<opml/>").contains("not a Foolscap backup"));
    assert!(says(&mut here, "{\"kind\":\"something-else\",\"form\":1,\"made\":0,\"device\":\"a\",\"ops\":[]}").contains("not a Foolscap backup"));
    assert!(says(&mut here, &good.replace("\"form\":1", "\"form\":2")).contains("newer Foolscap"));
    // Numbers no Foolscap would write, and a change with no name to it.
    let mut other = Library::in_memory().unwrap();
    assert!(says(&mut other, &good.replace("\"seq\":1,", "\"seq\":18446744073709551615,")).contains("did not write"));
    assert!(says(&mut other, &good.replace("\"lamport\":1,", "\"lamport\":9007199254740993,")).contains("did not write"));
    assert!(says(&mut other, &good.replace("\"field\":\"address\"", "\"field\":\"\"")).contains("did not write"));
    assert!(other.feeds().unwrap().is_empty());
    assert_eq!(here.store().levels().unwrap(), before);

    assert!(backup::is_backup(&good));
    assert!(!backup::is_backup("<?xml version=\"1.0\"?><opml/>"));
}
