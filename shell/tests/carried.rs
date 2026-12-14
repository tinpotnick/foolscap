//! The open index comes with the app (SPEC.md §6.1).

use foolscap_shell::Shell;
use serde_json::json;

#[test]
fn the_index_that_came_with_the_app_is_shown_when_it_cannot_be_reached() {
    // Nothing answers here, and nothing leaves this machine.
    std::env::set_var("FOOLSCAP_INDEX", "http://127.0.0.1:9/somewhere/index.opml");
    let dir = std::env::temp_dir().join(format!("foolscap-carried-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let shell = Shell::open(&dir).unwrap();

    let offered = shell.call("lists", &json!({})).unwrap();
    let address = offered["index"]["address"].as_str().unwrap().to_string();
    assert_eq!(offered["index"]["followed"], false);

    let index = shell.call("list_open", &json!({ "address": address })).unwrap();
    assert_eq!(index["title"], "The open index");
    assert_eq!(index["problem"], "carried");
    let names = index["names"].as_array().unwrap();
    assert!(names.iter().all(|n| n["list"] == true));
    let history = names.iter().find(|n| n["title"] == "History").expect("the index names a history list");
    assert_eq!(history["under"], "Podcasts, by subject");
    // Named by a path alone, so it is found beside the index.
    assert_eq!(history["address"], "http://127.0.0.1:9/somewhere/podcasts/history.opml");

    // The lists the index keeps itself came with the app too.
    let list = shell.call("list_open", &json!({ "address": history["address"] })).unwrap();
    assert_eq!(list["title"], "Podcasts: History");
    let feeds = list["names"].as_array().unwrap();
    assert!(feeds.len() >= 3 && feeds.iter().all(|n| n["list"] == false && n["followed"].is_null()));

    // A name is found in what came with the app, with nobody asked.
    let found = shell.call("find", &json!({ "words": "in our time" })).unwrap();
    assert_eq!(found["lists"][0]["title"], "In Our Time");
    assert_eq!(found["lists"][0]["from"]["title"], "Podcasts: History");

    // A store that kept an older app's copy, and then could not reach
    // the index, shows what came with this app and not what it kept.
    drop(shell);
    {
        let mut library = foolscap_core::library::Library::open(&dir.join("foolscap.db")).unwrap();
        let old = foolscap_core::opml::read_list(
            r#"<opml version="2.0"><head><title>The open index</title></head><body><outline text="Podcasts, by subject"><outline type="include" text="Only this" url="podcasts/only.opml"/></outline></body></opml>"#,
            &address,
        )
        .unwrap();
        library.store_list(&address, &old, foolscap_core::now()).unwrap();
        library.note_list_problem(&address, "nothing is at that address any more").unwrap();
    }
    let shell = Shell::open(&dir).unwrap();
    let again = shell.call("list_open", &json!({ "address": address })).unwrap();
    assert_eq!(again["problem"], "carried");
    let names = again["names"].as_array().unwrap();
    assert!(names.iter().any(|n| n["title"] == "World news" && n["under"] == "Reading, by subject"));
    assert!(names.iter().all(|n| n["title"] != "Only this" || n["gone"] == true));

    // A list kept by someone else did not come with the app, and says so
    // in plain words when it cannot be reached.
    let elsewhere = shell.call("list_open", &json!({ "address": "http://127.0.0.1:9/elsewhere/history.opml" })).unwrap_err();
    assert!(elsewhere.starts_with("could not reach the site"), "{elsewhere}");
    let _ = std::fs::remove_dir_all(&dir);
}
