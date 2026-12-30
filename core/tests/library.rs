//! Shelves and what they do to the things on them (SPEC.md §4).

use foolscap_core::library::{Library, Scope};
use foolscap_core::{feed, opml};

const PODCAST: &[u8] = include_bytes!("feeds/podcast.xml");
const BLOG: &[u8] = include_bytes!("feeds/blog.xml");
const PODCAST_AT: &str = "https://example.org/arabic/feed.xml";
const BLOG_AT: &str = "https://blog.example.net/atom.xml";

/// Follow a feed and hand over what a fetch would have brought.
fn follow(library: &mut Library, address: &str, bytes: &[u8], shelf: &str) -> String {
    let id = library.subscribe(address, shelf).unwrap();
    let parsed = feed::parse(bytes, address).unwrap();
    library.store_fetched(&id, &parsed, None, None).unwrap();
    id
}

fn titles(library: &Library, shelf: &str) -> Vec<String> {
    library.entries(Scope::Shelf(shelf), false).unwrap().into_iter().map(|e| e.title).collect()
}

fn key(library: &Library, feed: &str, title_start: &str) -> String {
    library
        .entries(Scope::Feed(feed), true)
        .unwrap()
        .into_iter()
        .find(|e| e.title.starts_with(title_start))
        .unwrap()
        .key
}

/// Hand everything each holds to the other, as two devices meeting would.
fn meet(a: &mut Library, b: &mut Library) {
    let to_b = a.store().ops_beyond(&b.store().levels().unwrap()).unwrap();
    let to_a = b.store().ops_beyond(&a.store().levels().unwrap()).unwrap();
    b.store_mut().receive(to_b).unwrap();
    a.store_mut().receive(to_a).unwrap();
}

#[test]
fn a_new_library_has_three_shelves_and_has_recorded_nothing() {
    let library = Library::in_memory().unwrap();
    let names: Vec<String> = library.shelves().unwrap().into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["News", "Keep", "Study"]);
    assert!(library.store().levels().unwrap().is_empty(), "the starters are not changes");
    let study = library.shelf("study").unwrap();
    assert_eq!(study.speed, 0.8);
    assert_eq!(study.skip_back, 5);
    assert_eq!(library.shelf("NEWS").unwrap().id, "news", "found by name, capitals ignored");
}

#[test]
fn on_a_news_shelf_finished_things_go_and_the_newest_is_first() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "news");
    assert_eq!(
        titles(&library, "news"),
        ["Lesson 3: At the market", "Lesson 2: Greetings", "Lesson 1: The alphabet"]
    );
    library.finish(&key(&library, &feed, "Lesson 3")).unwrap();
    assert_eq!(titles(&library, "news"), ["Lesson 2: Greetings", "Lesson 1: The alphabet"]);
    // Still there when everything is asked for, and marked.
    let all = library.entries(Scope::Shelf("news"), true).unwrap();
    assert_eq!(all.len(), 3);
    assert!(all[0].done);
}

#[test]
fn on_a_study_shelf_finished_things_stay_oldest_first_and_are_counted() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "study");
    let first = key(&library, &feed, "Lesson 1");
    library.finish(&first).unwrap();
    library.finish(&first).unwrap();
    library.finish(&first).unwrap();
    let shown = library.entries(Scope::Shelf("study"), false).unwrap();
    assert_eq!(
        shown.iter().map(|e| e.title.as_str()).collect::<Vec<_>>(),
        ["Lesson 1: The alphabet", "Lesson 2: Greetings", "Lesson 3: At the market"]
    );
    assert!(shown[0].done);
    assert_eq!(shown[0].times, 3);
    assert!(shown[0].last_finished.is_some());
    assert_eq!(shown[1].times, 0);
}

#[test]
fn a_shelf_can_let_finished_things_stay_for_a_while() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "news");
    library.set_shelf("news", "finished", "stays-a-while").unwrap();
    assert_eq!(library.shelf("news").unwrap().finished_days, 7, "a week unless told otherwise");
    library.finish(&key(&library, &feed, "Lesson 3")).unwrap();
    let shown = library.entries(Scope::Shelf("news"), false).unwrap();
    assert_eq!(shown.len(), 3, "finished a moment ago: still here");
    assert!(shown[0].done);
    // With no days allowed it has already outstayed them.
    library.set_shelf("news", "finished-days", "0").unwrap();
    assert_eq!(titles(&library, "news"), ["Lesson 2: Greetings", "Lesson 1: The alphabet"]);
    assert_eq!(library.entries(Scope::Shelf("news"), true).unwrap().len(), 3);
    assert!(library.set_shelf("news", "finished-days", "-2").is_err());
}

#[test]
fn a_feed_has_an_about_and_a_cover_that_is_fetched_once() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "study");
    let about = library.feed(&feed).unwrap();
    assert_eq!(about.description.as_deref(), Some("Short lessons."));
    assert_eq!(about.cover, None);

    // Never tried: wanted, and it says where to look.
    let wanted = library.cover_wanted(&feed).unwrap().expect("a cover is wanted");
    assert_eq!(wanted.image.as_deref(), Some("https://example.org/arabic/cover.jpg"));
    assert_eq!(wanted.site.as_deref(), Some("https://example.org/arabic"));

    // None found: noted, and not asked for again straight away.
    library.store_cover(&feed, wanted.image.as_deref(), None).unwrap();
    assert!(library.cover_wanted(&feed).unwrap().is_none());
    assert_eq!(library.cover(&feed).unwrap(), None);

    // Found: kept, and the feed says it has one.
    library.store_cover(&feed, wanted.image.as_deref(), Some(b"picture")).unwrap();
    assert!(library.cover_wanted(&feed).unwrap().is_none());
    assert_eq!(library.cover(&feed).unwrap().as_deref(), Some(b"picture".as_slice()));
    assert!(library.feed(&feed).unwrap().cover.is_some());

    // The feed names a different picture: wanted again. If that one cannot
    // be had, the old one stays.
    let changed = String::from_utf8_lossy(PODCAST).replace("cover.jpg", "new-cover.jpg");
    let parsed = foolscap_core::feed::parse(changed.as_bytes(), PODCAST_AT).unwrap();
    library.store_fetched(&feed, &parsed, None, None).unwrap();
    let wanted = library.cover_wanted(&feed).unwrap().expect("the new cover is wanted");
    assert_eq!(wanted.image.as_deref(), Some("https://example.org/arabic/new-cover.jpg"));
    library.store_cover(&feed, wanted.image.as_deref(), None).unwrap();
    assert_eq!(library.cover(&feed).unwrap().as_deref(), Some(b"picture".as_slice()));

    // Unfollowed: the cover goes with the rest of what was fetched.
    library.unsubscribe(&feed).unwrap();
    assert_eq!(library.cover(&feed).unwrap(), None);
}

#[test]
fn moving_a_feed_changes_how_it_is_treated() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "news");
    library.finish(&key(&library, &feed, "Lesson 3")).unwrap();
    assert_eq!(titles(&library, "news").len(), 2);
    library.move_feed(&feed, "Keep").unwrap();
    assert!(titles(&library, "news").is_empty());
    assert_eq!(titles(&library, "keep").len(), 3, "on Keep the finished one is back in view");
}

#[test]
fn where_a_finished_entry_starts_is_the_shelfs_choice() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "study");
    let lesson = key(&library, &feed, "Lesson 2");
    library.set_position(&lesson, 200.0).unwrap();
    assert_eq!(library.start_position(&lesson).unwrap(), 200.0, "unfinished: carry on");
    library.finish(&lesson).unwrap();
    assert_eq!(library.start_position(&lesson).unwrap(), 0.0, "finished: from the beginning");
    library.set_shelf("study", "restart", "where-stopped").unwrap();
    assert_eq!(library.start_position(&lesson).unwrap(), 200.0);
}

#[test]
fn marking_as_new_brings_it_back_without_forgetting_the_count() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "news");
    let lesson = key(&library, &feed, "Lesson 3");
    library.set_position(&lesson, 90.0).unwrap();
    library.finish(&lesson).unwrap();
    library.mark_new(&lesson).unwrap();
    let e = library.entry(&lesson).unwrap();
    assert!(!e.done);
    assert_eq!(e.position, 0.0);
    assert_eq!(e.times, 1);
    assert_eq!(titles(&library, "news").len(), 3);
}

#[test]
fn one_entry_can_be_kept_apart_from_its_feed() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "news");
    let lesson = key(&library, &feed, "Lesson 2");
    library.keep(&lesson, "Keep").unwrap();
    assert_eq!(titles(&library, "keep"), ["Lesson 2: Greetings"]);
    assert_eq!(titles(&library, "news").len(), 2, "it has left its feed's shelf");
    let e = library.entry(&lesson).unwrap();
    assert!(e.kept);
    assert_eq!(e.shelf, "keep");
    // On Keep it stays once finished.
    library.finish(&lesson).unwrap();
    assert_eq!(titles(&library, "keep"), ["Lesson 2: Greetings"]);

    library.unkeep(&lesson).unwrap();
    assert!(titles(&library, "keep").is_empty());
    assert_eq!(titles(&library, "news").len(), 2, "back with its feed, where finished things go");
}

#[test]
fn a_kept_entry_outlives_its_feed_and_shows_on_a_device_that_never_fetched_it() {
    let mut phone = Library::in_memory().unwrap();
    let feed = follow(&mut phone, PODCAST_AT, PODCAST, "news");
    let lesson = key(&phone, &feed, "Lesson 3");
    phone.keep(&lesson, "Keep").unwrap();

    let mut laptop = Library::in_memory().unwrap();
    meet(&mut phone, &mut laptop);
    // The laptop follows the feed now but has fetched nothing.
    assert_eq!(laptop.feeds().unwrap().len(), 1);
    let on_laptop = laptop.entries(Scope::Shelf("keep"), false).unwrap();
    assert_eq!(on_laptop.len(), 1);
    assert_eq!(on_laptop[0].title, "Lesson 3: At the market");
    assert_eq!(on_laptop[0].audio.as_deref(), Some("http://media.example.org/arabic/3.mp3?src=feed"));
    assert_eq!(on_laptop[0].seconds, Some(605));

    phone.unsubscribe(&feed).unwrap();
    assert!(phone.feeds().unwrap().is_empty());
    assert_eq!(titles(&phone, "keep"), ["Lesson 3: At the market"]);
    assert_eq!(phone.entry(&lesson[..6]).unwrap().title, "Lesson 3: At the market");
}

#[test]
fn two_devices_following_the_same_address_hold_one_feed() {
    let mut phone = Library::in_memory().unwrap();
    let mut laptop = Library::in_memory().unwrap();
    let a = follow(&mut phone, PODCAST_AT, PODCAST, "study");
    let b = follow(&mut laptop, PODCAST_AT, PODCAST, "study");
    assert_eq!(a, b);
    phone.finish(&key(&phone, &a, "Lesson 1")).unwrap();
    laptop.set_position(&key(&laptop, &b, "Lesson 2"), 45.0).unwrap();
    meet(&mut phone, &mut laptop);
    assert_eq!(phone.feeds().unwrap().len(), 1);
    assert_eq!(laptop.feeds().unwrap().len(), 1);
    let on_laptop = laptop.entries(Scope::Shelf("study"), false).unwrap();
    assert!(on_laptop[0].done, "the laptop knows what the phone heard");
    assert_eq!(phone.entry(&key(&phone, &a, "Lesson 2")).unwrap().position, 45.0);
}

#[test]
fn a_shelf_changed_on_one_device_is_not_undone_by_another_starting_fresh() {
    let mut phone = Library::in_memory().unwrap();
    phone.set_shelf("study", "speed", "0.6").unwrap();
    // A laptop installed later, which has made changes of its own.
    let mut laptop = Library::in_memory().unwrap();
    laptop.add_shelf("Music").unwrap();
    laptop.set_shelf("news", "skip-forward", "45").unwrap();
    meet(&mut phone, &mut laptop);
    for library in [&phone, &laptop] {
        assert_eq!(library.shelf("study").unwrap().speed, 0.6);
        assert_eq!(library.shelf("news").unwrap().skip_forward, 45);
        assert_eq!(library.shelves().unwrap().len(), 4);
    }
}

#[test]
fn shelf_settings_are_checked_and_refused_in_plain_words() {
    let mut library = Library::in_memory().unwrap();
    let refused = |r: foolscap_core::Result<()>| r.unwrap_err().0;
    assert!(refused(library.set_shelf("study", "order", "sideways")).contains("not a choice for \"order\""));
    assert!(refused(library.set_shelf("study", "speed", "fast")).contains("is a number"));
    assert!(refused(library.set_shelf("study", "speed", "9")).contains("between 0.25 and 4"));
    assert!(refused(library.set_shelf("study", "count-new", "maybe")).contains("yes or no"));
    assert!(refused(library.set_shelf("study", "colour", "red")).contains("no setting called"));
    assert!(refused(library.set_shelf("study", "name", "News")).contains("already a shelf"));
    assert!(library.store().levels().unwrap().is_empty(), "a refusal records nothing");

    library.set_shelf("study", "finished", "goes").unwrap();
    library.set_shelf("study", "count-new", "yes").unwrap();
    library.set_shelf("study", "name", "Arabic").unwrap();
    let shelf = library.shelf("Arabic").unwrap();
    assert_eq!(shelf.id, "study");
    assert!(shelf.count_new);
}

#[test]
fn a_shelf_with_things_on_it_cannot_be_removed() {
    let mut library = Library::in_memory().unwrap();
    let music = library.add_shelf("Music").unwrap();
    assert!(library.add_shelf("music").is_err(), "one name, one shelf");
    let feed = follow(&mut library, PODCAST_AT, PODCAST, &music.id);
    assert!(library.remove_shelf("Music").unwrap_err().0.contains("still has things on it"));
    library.move_feed(&feed, "news").unwrap();
    library.remove_shelf("Music").unwrap();
    assert!(library.shelf("Music").is_err());
}

#[test]
fn a_feeds_history_does_not_arrive_as_new() {
    // A feed with ten episodes, a week apart.
    let mut parsed = feed::parse(PODCAST, PODCAST_AT).unwrap();
    let pattern = parsed.entries[0].clone();
    parsed.entries = (1..=10)
        .map(|n| foolscap_core::feed::ParsedEntry {
            id: format!("episode-{n}"),
            title: format!("Episode {n:02}"),
            published: Some(1_790_000_000 + n * 7 * 86400),
            ..pattern.clone()
        })
        .collect();
    let mut library = Library::in_memory().unwrap();
    let id = library.subscribe(PODCAST_AT, "news").unwrap();
    library.store_fetched(&id, &parsed, None, None).unwrap();

    assert_eq!(titles(&library, "news"), ["Episode 10", "Episode 09", "Episode 08"], "only the newest few are new");
    let all = library.entries(Scope::Shelf("news"), true).unwrap();
    assert_eq!(all.len(), 10, "the history is there when asked for");
    assert!(all[3].before && !all[2].before);

    // Starting an old one brings it into view; so does marking it as new.
    library.set_position(&key(&library, &id, "Episode 02"), 30.0).unwrap();
    library.mark_new(&key(&library, &id, "Episode 01")).unwrap();
    assert_eq!(titles(&library, "news"), ["Episode 10", "Episode 09", "Episode 08", "Episode 02", "Episode 01"]);

    // What is published later is new, and the line does not move.
    parsed.entries.push(foolscap_core::feed::ParsedEntry {
        id: "episode-11".into(),
        title: "Episode 11".into(),
        published: Some(1_790_000_000 + 11 * 7 * 86400),
        ..pattern.clone()
    });
    library.store_fetched(&id, &parsed, None, None).unwrap();
    assert_eq!(titles(&library, "news").len(), 6);

    // On a shelf where things stay, the whole history is on show.
    library.move_feed(&id, "keep").unwrap();
    assert_eq!(titles(&library, "keep").len(), 11);
}

#[test]
fn words_and_audio_share_a_shelf() {
    let mut library = Library::in_memory().unwrap();
    follow(&mut library, PODCAST_AT, PODCAST, "news");
    follow(&mut library, BLOG_AT, BLOG, "news");
    let shown = library.entries(Scope::Shelf("news"), false).unwrap();
    assert_eq!(shown.len(), 5);
    assert_eq!(shown[0].title, "On keeping things", "newest first across both");
    assert!(shown[0].audio.is_none());
    assert_eq!(shown[0].feed_title, "A Small Blog");
    assert!(shown[1].audio.is_some());
}

#[test]
fn fetching_again_adds_only_what_is_new_and_follows_corrections() {
    let mut library = Library::in_memory().unwrap();
    let id = library.subscribe(PODCAST_AT, "news").unwrap();
    let mut parsed = feed::parse(PODCAST, PODCAST_AT).unwrap();
    let newest = parsed.entries.remove(0);
    assert_eq!(library.store_fetched(&id, &parsed, None, None).unwrap(), 2);
    library.finish(&key(&library, &id, "Lesson 2")).unwrap();

    parsed.entries.insert(0, newest);
    parsed.entries[1].title = "Lesson 2: Greetings (corrected)".into();
    assert_eq!(library.store_fetched(&id, &parsed, None, None).unwrap(), 1);
    let all = library.entries(Scope::Feed(&id), true).unwrap();
    assert_eq!(all.len(), 3);
    assert_eq!(all[1].title, "Lesson 2: Greetings (corrected)");
    assert!(all[1].done, "what was heard is still heard");
}

#[test]
fn feeds_and_entries_are_found_by_part_of_a_name_or_key() {
    let mut library = Library::in_memory().unwrap();
    let pod = follow(&mut library, PODCAST_AT, PODCAST, "news");
    follow(&mut library, BLOG_AT, BLOG, "news");
    assert_eq!(library.feed("arabic").unwrap().id, pod);
    assert_eq!(library.feed(&pod[..5]).unwrap().id, pod);
    assert!(library.feed("a").unwrap_err().0.contains("more than one"));
    assert!(library.feed("zebra").unwrap_err().0.contains("nothing followed matches"));
    let lesson = key(&library, &pod, "Lesson 1");
    assert_eq!(library.entry(&lesson[..8]).unwrap().key, lesson);
    assert!(library.entry("zzzz").is_err());
}

#[test]
fn subscriptions_leave_and_return_as_opml() {
    let mut library = Library::in_memory().unwrap();
    follow(&mut library, PODCAST_AT, PODCAST, "study");
    follow(&mut library, BLOG_AT, BLOG, "news");
    let text = opml::export(&library).unwrap();
    assert!(text.contains("<outline text=\"Study\">"));

    let mut other = Library::in_memory().unwrap();
    let added = opml::import(&mut other, &text, "news").unwrap();
    assert_eq!(added.len(), 2);
    let feeds = other.feeds().unwrap();
    assert_eq!(
        feeds.iter().map(|f| f.title.as_str()).collect::<Vec<_>>(),
        ["A Small Blog", "Arabic in Ten Minutes"],
        "named from the file until fetched"
    );
    assert!(opml::import(&mut other, &text, "news").unwrap().is_empty(), "a second time adds nothing");
}

// ---- Downloads ----------------------------------------------------------

fn to_fetch(library: &Library) -> Vec<String> {
    let plan = library.download_plan().unwrap();
    plan.fetch.iter().map(|w| library.entry(&w.key).unwrap().title).collect()
}

fn held(library: &mut Library, feed: &str, title: &str) -> String {
    let k = key(library, feed, title);
    library.note_download(&k, &format!("{k}.mp3"), 1000).unwrap();
    k
}

#[test]
fn a_shelf_downloads_the_next_few_in_its_own_order() {
    let mut library = Library::in_memory().unwrap();
    // News: newest first, the next three not finished.
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "news");
    library.set_shelf("news", "download-count", "2").unwrap();
    assert_eq!(to_fetch(&library), ["Lesson 3: At the market", "Lesson 2: Greetings"]);
    // Study: oldest first, so the next lessons, and on past what is heard.
    library.move_feed(&feed, "study").unwrap();
    library.set_shelf("study", "download-count", "2").unwrap();
    assert_eq!(to_fetch(&library), ["Lesson 1: The alphabet", "Lesson 2: Greetings"]);
    library.finish(&key(&library, &feed, "Lesson 1")).unwrap();
    assert_eq!(to_fetch(&library), ["Lesson 2: Greetings", "Lesson 3: At the market"]);
    // Everything, and only when asked.
    library.set_shelf("study", "download", "everything").unwrap();
    assert_eq!(to_fetch(&library).len(), 3);
    library.set_shelf("study", "download", "when-asked").unwrap();
    assert!(to_fetch(&library).is_empty());
}

#[test]
fn what_is_downloaded_is_not_fetched_again_and_shows_as_on_the_device() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "study");
    let first = held(&mut library, &feed, "Lesson 1");
    assert_eq!(to_fetch(&library), ["Lesson 2: Greetings", "Lesson 3: At the market"]);
    assert!(library.entry(&first).unwrap().downloaded);
    assert_eq!(library.download_file(&first).unwrap(), Some(format!("{first}.mp3")));
    assert_eq!(library.downloads_held().unwrap(), (1, 1000));
    let listed = library.entries(Scope::Shelf("study"), true).unwrap();
    assert_eq!(listed.iter().filter(|e| e.downloaded).count(), 1);
}

#[test]
fn a_download_goes_when_its_shelf_says_and_not_before() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "news");
    let k = held(&mut library, &feed, "Lesson 3");
    assert!(library.download_plan().unwrap().remove.is_empty(), "not finished: it stays");
    // News removes after finishing.
    library.finish(&k).unwrap();
    let plan = library.download_plan().unwrap();
    assert_eq!(plan.remove.iter().map(|h| h.key.as_str()).collect::<Vec<_>>(), [k.as_str()]);
    assert!(!plan.fetch.iter().any(|w| w.key == k), "and is not fetched again");
    // A number of days after finishing: not yet.
    library.set_shelf("news", "remove", "after-days").unwrap();
    assert!(library.download_plan().unwrap().remove.is_empty());
    library.set_shelf("news", "remove-days", "0").unwrap();
    assert_eq!(library.download_plan().unwrap().remove.len(), 1);
    // Never.
    library.set_shelf("news", "remove", "never").unwrap();
    assert!(library.download_plan().unwrap().remove.is_empty());
    // Removed: the entry says so.
    library.note_download_removed(&k).unwrap();
    assert!(!library.entry(&k).unwrap().downloaded);
    assert_eq!(library.downloads_held().unwrap(), (0, 0));
}

#[test]
fn asking_by_hand_overrides_the_shelf_and_so_does_removing_by_hand() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "keep");
    assert!(to_fetch(&library).is_empty(), "Keep downloads only when asked");
    let k = key(&library, &feed, "Lesson 2");
    library.ask_download(&k).unwrap();
    assert_eq!(to_fetch(&library), ["Lesson 2: Greetings"]);
    assert!(library.entry(&k).unwrap().asked);
    library.note_download(&k, "two.mp3", 5).unwrap();
    assert!(!library.entry(&k).unwrap().asked);
    assert!(library.download_plan().unwrap().spare.is_empty(), "asked for by hand: never spare");

    // On a shelf that downloads the next few, something removed by hand is
    // not fetched again until asked for.
    library.move_feed(&feed, "study").unwrap();
    let first = key(&library, &feed, "Lesson 1");
    assert!(to_fetch(&library).contains(&"Lesson 1: The alphabet".to_string()));
    assert!(library.refuse_download(&first).unwrap().is_empty());
    assert!(!to_fetch(&library).contains(&"Lesson 1: The alphabet".to_string()));
    assert_eq!(library.refuse_download(&k).unwrap(), ["two.mp3"]);
    assert!(!library.entry(&k).unwrap().downloaded);
    library.ask_download(&first).unwrap();
    assert_eq!(to_fetch(&library)[0], "Lesson 1: The alphabet", "what was asked for comes first");

}

#[test]
fn a_shelfs_download_rule_covers_articles_as_it_covers_episodes() {
    let mut library = Library::in_memory().unwrap();
    // Keep downloads only when asked: nothing by itself.
    let blog = follow(&mut library, BLOG_AT, BLOG, "keep");
    assert!(to_fetch(&library).is_empty());
    let article = library.entries(Scope::Feed(&blog), true).unwrap()[0].key.clone();
    library.ask_download(&article).unwrap();
    let plan = library.download_plan().unwrap();
    assert_eq!(plan.fetch.len(), 1);
    assert_eq!(plan.fetch[0].address, None, "an article: its pictures are named in its words");
    assert!(plan.fetch[0].pictures);
    let pictures = [("https://blog.example.net/a.png".to_string(), format!("{article}-0.png"))];
    library.note_pictures(&article, &pictures, 700).unwrap();
    assert!(library.entry(&article).unwrap().downloaded);
    assert_eq!(library.pictures(&article).unwrap(), pictures);
    assert!(library.download_plan().unwrap().fetch.is_empty());
    assert_eq!(library.refuse_download(&article).unwrap(), [format!("{article}-0.png")]);
    assert!(library.pictures(&article).unwrap().is_empty());

    // News brings the next few by itself, with nothing pressed.
    library.move_feed(&blog, "news").unwrap();
    let plan = library.download_plan().unwrap();
    let new = library.entries(Scope::Shelf("news"), false).unwrap().len();
    assert_eq!(plan.fetch.len(), new.min(3) - 1, "all but the one taken off by hand");
    assert!(plan.fetch.iter().all(|w| w.address.is_none() && w.pictures));
    // Where the shelf leaves pictures out, the article still comes, without them.
    library.set_shelf("news", "pictures", "leave-out").unwrap();
    assert!(library.download_plan().unwrap().fetch.iter().all(|w| !w.pictures));
    // Opened, and so finished, on a shelf where finished episodes go at
    // once: the article is not taken away from under the reader.
    let other = library.download_plan().unwrap().fetch[0].key.clone();
    library.note_pictures(&other, &[], 0).unwrap();
    library.finish(&other).unwrap();
    assert!(library.download_plan().unwrap().remove.is_empty());
    // Unless asked for by hand, which is saying yes to them.
    library.ask_download(&article).unwrap();
    assert!(library.download_plan().unwrap().fetch[0].pictures);
}

#[test]
fn what_is_pinned_comes_first_stays_when_finished_and_stays_downloaded() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "news");
    let first = key(&library, &feed, "Lesson 1");
    library.pin(&first, true).unwrap();
    assert!(library.entry(&first).unwrap().pinned);
    assert_eq!(titles(&library, "news")[0], "Lesson 1: The alphabet", "first, though News is newest first");
    // Wanted on the device, ahead of nothing but what was asked for.
    assert!(to_fetch(&library).contains(&"Lesson 1: The alphabet".to_string()));
    library.note_download(&first, "one.mp3", 5).unwrap();
    // Finished: still there, still downloaded, on a shelf where both go.
    library.finish(&first).unwrap();
    assert_eq!(titles(&library, "news")[0], "Lesson 1: The alphabet");
    let plan = library.download_plan().unwrap();
    assert!(plan.remove.is_empty() && plan.spare.is_empty());
    // On a shelf that downloads only when asked, pinning is asking.
    library.move_feed(&feed, "keep").unwrap();
    let second = key(&library, &feed, "Lesson 2");
    library.pin(&second, true).unwrap();
    assert_eq!(to_fetch(&library), ["Lesson 2: Greetings"]);
    // Let go: back in its place, and gone from News once finished.
    library.move_feed(&feed, "news").unwrap();
    library.pin(&first, false).unwrap();
    library.pin(&second, false).unwrap();
    assert!(!titles(&library, "news").contains(&"Lesson 1: The alphabet".to_string()));
    assert_eq!(library.download_plan().unwrap().remove.len(), 1);
}

#[test]
fn a_pin_is_a_change_and_reaches_other_devices() {
    let mut a = Library::in_memory().unwrap();
    let mut b = Library::in_memory().unwrap();
    let feed = follow(&mut a, PODCAST_AT, PODCAST, "study");
    let k = key(&a, &feed, "Lesson 2");
    a.pin(&k, true).unwrap();
    let ops = a.store().ops_beyond(&b.store().levels().unwrap()).unwrap();
    b.store_mut().receive(ops).unwrap();
    let parsed = feed::parse(PODCAST, PODCAST_AT).unwrap();
    b.store_fetched(&feed, &parsed, None, None).unwrap();
    assert!(b.entry(&k).unwrap().pinned);
}

#[test]
fn something_asked_for_after_it_was_finished_is_not_removed_at_once() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "news");
    let k = key(&library, &feed, "Lesson 1");
    library.finish(&k).unwrap();
    library.ask_download(&k).unwrap();
    assert_eq!(to_fetch(&library)[0], "Lesson 1: The alphabet");
    library.note_download(&k, "one.mp3", 5).unwrap();
    assert!(library.download_plan().unwrap().remove.is_empty());
}

#[test]
fn downloads_left_behind_are_spare_or_removed() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "news");
    library.set_shelf("news", "download-count", "1").unwrap();
    let old = held(&mut library, &feed, "Lesson 1");
    held(&mut library, &feed, "Lesson 3");
    // Lesson 1 is no longer one of the next few: kept until room is needed.
    let plan = library.download_plan().unwrap();
    assert_eq!(plan.spare.iter().map(|h| h.key.as_str()).collect::<Vec<_>>(), [old.as_str()]);
    assert!(plan.remove.is_empty());
    // A failed download is left alone for a while.
    let two = key(&library, &feed, "Lesson 2");
    library.set_shelf("news", "download", "everything").unwrap();
    assert_eq!(to_fetch(&library), ["Lesson 2: Greetings"]);
    library.note_download_failed(&two, "could not reach the site").unwrap();
    assert!(to_fetch(&library).is_empty());
    // The feed is unfollowed: its downloads go.
    library.unsubscribe(&feed).unwrap();
    assert_eq!(library.download_plan().unwrap().remove.len(), 2);
}

#[test]
fn this_device_has_settings_of_its_own_that_are_not_changes() {
    let mut library = Library::in_memory().unwrap();
    let before = library.store().levels().unwrap();
    assert_eq!(library.device_setting("fetch-every").unwrap(), 1440.0);
    assert_eq!(library.device_setting("download-space").unwrap(), 5000.0);
    library.set_device_setting("fetch-every", "15").unwrap();
    assert_eq!(library.device_setting("fetch-every").unwrap(), 15.0);
    assert!(library.set_device_setting("fetch-every", "-1").is_err());
    assert!(library.set_device_setting("fetch-every", "often").is_err());
    assert!(library.set_device_setting("volume", "3").is_err());
    assert_eq!(library.store().levels().unwrap(), before, "nothing to sync");
}

// ---- Whole articles -----------------------------------------------------

#[test]
fn a_feed_can_be_set_to_fetch_its_articles_whole() {
    let mut library = Library::in_memory().unwrap();
    let blog = follow(&mut library, BLOG_AT, BLOG, "news");
    assert!(library.wholes_wanted().unwrap().is_empty(), "not unless the feed is set so");
    library.set_feed_whole(&blog, true).unwrap();
    assert!(library.feed(&blog).unwrap().whole);
    let wanted = library.wholes_wanted().unwrap();
    let new = library.entries(Scope::Shelf("news"), false).unwrap();
    assert_eq!(wanted.len(), new.len(), "what is new, not the feed's history");
    assert!(wanted.iter().all(|(_, link)| link.starts_with("https://")));

    // Kept: the entry reads whole, lists say it is here, and it is not wanted again.
    let (key, _) = wanted[0].clone();
    library.store_whole(&key, "<p>All of it.</p>").unwrap();
    assert_eq!(library.entry(&key).unwrap().whole.as_deref(), Some("<p>All of it.</p>"));
    let listed = library.entries(Scope::Feed(&blog), true).unwrap();
    let line = listed.iter().find(|e| e.key == key).unwrap();
    assert!(line.has_whole && line.whole.is_none(), "a list says so without reading the words");
    assert_eq!(library.wholes_wanted().unwrap().len(), wanted.len() - 1);

    // A fetch of the feed does not undo it.
    let parsed = feed::parse(BLOG, BLOG_AT).unwrap();
    library.store_fetched(&blog, &parsed, None, None).unwrap();
    assert!(library.entry(&key).unwrap().has_whole);

    // One that failed is left alone for a while; a finished one is not wanted.
    if let Some((second, _)) = library.wholes_wanted().unwrap().first().cloned() {
        library.note_whole_failed(&second).unwrap();
        assert!(!library.wholes_wanted().unwrap().iter().any(|(k, _)| *k == second));
    }
    for (k, _) in library.wholes_wanted().unwrap() {
        library.finish(&k).unwrap();
    }
    assert!(library.wholes_wanted().unwrap().is_empty());

    // Back to what the feed gave.
    library.drop_whole(&key).unwrap();
    assert!(!library.entry(&key).unwrap().has_whole);
    // An episode is never fetched whole: its words are notes, not the thing.
    let podcast = follow(&mut library, PODCAST_AT, PODCAST, "news");
    library.set_feed_whole(&podcast, true).unwrap();
    assert!(library.wholes_wanted().unwrap().iter().all(|(k, _)| library.entry(k).unwrap().audio.is_none()));
}

// ---- Clips --------------------------------------------------------------

fn heads(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}

#[test]
fn a_stretch_of_sound_and_a_passage_are_kept_in_one_scrapbook() {
    let mut library = Library::in_memory().unwrap();
    let podcast = follow(&mut library, PODCAST_AT, PODCAST, "study");
    let blog = follow(&mut library, BLOG_AT, BLOG, "news");
    let lesson = key(&library, &podcast, "Lesson 1");
    let article = library.entries(Scope::Feed(&blog), true).unwrap()[0].clone();

    let sound = library.clip_sound(&lesson, 12.5, 40.0, "  the greeting ", &heads(&["Greetings", " greetings ", ""])).unwrap();
    let words = library.clip_passage(&article.key, "  some   words\n to keep ", "", &heads(&["Greetings", "Writing"])).unwrap();
    assert!(library.clip_sound(&lesson, 5.0, 5.2, "", &[]).is_err(), "too short");
    assert!(library.clip_sound(&article.key, 0.0, 9.0, "", &[]).is_err(), "an article has no sound");
    assert!(library.clip_passage(&article.key, "   ", "", &[]).is_err());

    let clips = library.clips().unwrap();
    assert_eq!(clips.len(), 2);
    let s = library.clip(&sound).unwrap();
    assert!(s.is_sound());
    assert_eq!((s.from, s.to, s.note.as_str()), (12.5, 40.0, "the greeting"));
    assert_eq!(s.headings, ["Greetings"], "tidied, and none twice");
    assert_eq!(s.title, "Lesson 1: The alphabet");
    let w = library.clip(&words).unwrap();
    assert_eq!(w.passage.as_deref(), Some("some words to keep"));
    assert_eq!(w.title, article.title);
    assert_eq!(library.headings().unwrap(), [("Greetings".to_string(), 2), ("Writing".to_string(), 1)]);

    library.set_clip_note(&sound, "better").unwrap();
    library.set_clip_headings(&sound, &heads(&["Market"])).unwrap();
    library.trim_clip(&sound, 11.0, 41.0).unwrap();
    let s = library.clip(&sound).unwrap();
    assert_eq!((s.note.as_str(), s.from, s.to), ("better", 11.0, 41.0));
    assert_eq!(s.headings, ["Market"]);
    assert!(library.trim_clip(&words, 0.0, 9.0).is_err());

    // A clip stands alone: unfollow the feed and it is still there, titled.
    library.unsubscribe(&podcast).unwrap();
    assert_eq!(library.clip(&sound).unwrap().title, "Lesson 1: The alphabet");

    assert_eq!(library.remove_clip(&words).unwrap(), None);
    assert_eq!(library.clips().unwrap().len(), 1);
    assert!(library.clip(&words).is_err());
}

#[test]
fn an_episode_is_kept_on_the_device_until_its_clip_has_audio_of_its_own() {
    let mut library = Library::in_memory().unwrap();
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "keep"); // downloads only when asked
    let lesson = key(&library, &feed, "Lesson 2");
    assert!(to_fetch(&library).is_empty());
    let clip = library.clip_sound(&lesson, 2.0, 9.0, "", &[]).unwrap();
    assert_eq!(to_fetch(&library), ["Lesson 2: Greetings"], "wanted, for the clip to play from");
    assert!(library.clips_to_cut().unwrap().is_empty(), "nothing to cut from yet");

    library.note_download(&lesson, "two.mp3", 900).unwrap();
    let waiting = library.clips_to_cut().unwrap();
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].1, "two.mp3");
    // News lets finished things go, but not this one, yet.
    library.move_feed(&feed, "news").unwrap();
    library.finish(&lesson).unwrap();
    assert!(library.download_plan().unwrap().remove.is_empty());

    // Cut: the clip has its own file, and the episode may go.
    library.note_clip_cut(&waiting[0].0, "clip-x.mp3", 300).unwrap();
    assert_eq!(library.clip(&clip).unwrap().file.as_deref(), Some("clip-x.mp3"));
    assert!(library.clips_to_cut().unwrap().is_empty());
    assert_eq!(library.download_plan().unwrap().remove.len(), 1);

    // Its ends are moved: the old cut is not this clip, and it is cut again.
    library.trim_clip(&clip, 3.0, 9.0).unwrap();
    assert_eq!(library.clip(&clip).unwrap().file, None);
    assert_eq!(library.clips_to_cut().unwrap().len(), 1);
    // One that cannot be cut is not tried over and over.
    let again = library.clips_to_cut().unwrap();
    library.note_clip_cut(&again[0].0, "", 0).unwrap();
    assert!(library.clips_to_cut().unwrap().is_empty());
    assert_eq!(library.clip(&clip).unwrap().file, None);

    assert_eq!(library.remove_clip(&clip).unwrap(), None);
}

#[test]
fn a_clip_is_a_change_and_reaches_other_devices() {
    let mut a = Library::in_memory().unwrap();
    let mut b = Library::in_memory().unwrap();
    let feed = follow(&mut a, PODCAST_AT, PODCAST, "study");
    let k = key(&a, &feed, "Lesson 2");
    let id = a.clip_sound(&k, 1.0, 8.0, "hello", &heads(&["Greetings"])).unwrap();
    let ops = a.store().ops_beyond(&b.store().levels().unwrap()).unwrap();
    b.store_mut().receive(ops).unwrap();
    // The other device never fetched the feed's entries; the clip is whole all the same.
    let there = b.clip(&id).unwrap();
    assert_eq!((there.title.as_str(), there.note.as_str(), there.from, there.to), ("Lesson 2: Greetings", "hello", 1.0, 8.0));
    assert_eq!(there.headings, ["Greetings"]);
}

#[test]
fn up_next_is_a_line_of_your_own_across_shelves() {
    let mut library = Library::in_memory().unwrap();
    let pod = follow(&mut library, PODCAST_AT, PODCAST, "study");
    let blog = follow(&mut library, BLOG_AT, BLOG, "news");
    let (one, two, three) = (key(&library, &pod, "Lesson 1"), key(&library, &pod, "Lesson 2"), key(&library, &pod, "Lesson 3"));
    let titles = |l: &Library| l.up_next().unwrap().iter().map(|e| e.title.split(':').next().unwrap().to_string()).collect::<Vec<_>>();
    assert!(titles(&library).is_empty());

    library.line_up(&one, true).unwrap();
    library.line_up(&two, true).unwrap();
    library.line_up(&three, false).unwrap();
    assert_eq!(titles(&library), ["Lesson 3", "Lesson 1", "Lesson 2"]);
    // Lined up again, it moves; it is never there twice.
    library.line_up(&three, true).unwrap();
    assert_eq!(titles(&library), ["Lesson 1", "Lesson 2", "Lesson 3"]);
    // An article has nothing to play.
    let post = library.entries(Scope::Feed(&blog), true).unwrap()[0].key.clone();
    assert!(library.line_up(&post, true).unwrap_err().0.contains("nothing to play"));

    // Put in order by hand; what is not named keeps its place after.
    library.line_order(&[two.clone(), "nonsense".to_string()]).unwrap();
    assert_eq!(titles(&library), ["Lesson 2", "Lesson 1", "Lesson 3"]);
    library.line_remove(&one).unwrap();
    assert_eq!(titles(&library), ["Lesson 2", "Lesson 3"]);

    // It is yours, so it reaches your other devices.
    let mut other = Library::in_memory().unwrap();
    follow(&mut other, PODCAST_AT, PODCAST, "study");
    let ops = library.store().ops_beyond(&other.store().levels().unwrap()).unwrap();
    other.store_mut().receive(ops).unwrap();
    assert_eq!(titles(&other), ["Lesson 2", "Lesson 3"]);

    library.line_clear().unwrap();
    assert!(titles(&library).is_empty());
}

#[test]
fn what_is_lined_up_is_wanted_on_the_device() {
    let mut library = Library::in_memory().unwrap();
    let pod = follow(&mut library, PODCAST_AT, PODCAST, "keep"); // Keep downloads only when asked
    let two = key(&library, &pod, "Lesson 2");
    assert!(library.download_plan().unwrap().fetch.is_empty());
    library.line_up(&two, true).unwrap();
    let wanted: Vec<String> = library.download_plan().unwrap().fetch.into_iter().map(|w| w.key).collect();
    assert_eq!(wanted, std::slice::from_ref(&two));
    library.line_remove(&two).unwrap();
    assert!(library.download_plan().unwrap().fetch.is_empty());
}

#[test]
fn the_next_of_a_feed_is_its_own_in_the_shelfs_order_passing_over_what_has_gone() {
    let mut library = Library::in_memory().unwrap();
    // Two podcasts on one shelf, their episodes falling on the same days.
    let feed = follow(&mut library, PODCAST_AT, PODCAST, "study");
    let other = follow(&mut library, "https://example.org/other/feed.xml", PODCAST, "study");
    let next = |library: &Library, from: &str| -> Vec<String> {
        library.next_of_feed(from).unwrap().into_iter().map(|e| format!("{} of {}", &e.title[..8], e.feed == feed)).collect()
    };
    // Study is oldest first: after lesson 1 come this feed's 2 and 3, and none of the other's.
    let first = key(&library, &feed, "Lesson 1");
    assert_eq!(next(&library, &first), ["Lesson 2 of true", "Lesson 3 of true"]);
    assert!(library.next_of_feed(&key(&library, &feed, "Lesson 3")).unwrap().is_empty(), "the last has nothing after it");
    assert_eq!(library.next_of_feed(&key(&library, &other, "Lesson 2")).unwrap().len(), 1);

    // Where finished things go, a finished one is passed over; and newest first runs the other way.
    library.move_feed(&feed, "news").unwrap();
    let newest = key(&library, &feed, "Lesson 3");
    assert_eq!(next(&library, &newest), ["Lesson 2 of true", "Lesson 1 of true"]);
    library.finish(&key(&library, &feed, "Lesson 2")).unwrap();
    assert_eq!(next(&library, &newest), ["Lesson 1 of true"]);
    // The one playing has itself just finished: what follows is the same.
    library.finish(&newest).unwrap();
    assert_eq!(next(&library, &newest), ["Lesson 1 of true"]);

    // It is one of the shelf's choices for when one ends.
    library.set_shelf("news", "repeat", "feed").unwrap();
    assert_eq!(library.shelf("news").unwrap().repeat, foolscap_core::library::Repeat::Feed);
}

#[test]
fn a_store_read_the_old_way_has_its_feeds_read_afresh_once() {
    let dir = std::env::temp_dir().join(format!("foolscap-reader-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("foolscap.db");
    let said = |library: &Library, feed: &str| library.fetch_details(feed).unwrap().1;
    let feed = {
        let mut library = Library::open(&path).unwrap();
        let feed = library.subscribe(PODCAST_AT, "news").unwrap();
        let parsed = feed::parse(PODCAST, PODCAST_AT).unwrap();
        library.store_fetched(&feed, &parsed, Some("as-it-was"), None).unwrap();
        feed
    };
    // Opened again by the same reader, what the server said is still held.
    assert_eq!(said(&Library::open(&path).unwrap(), &feed).as_deref(), Some("as-it-was"));
    // A store from before the reader was mended says nothing of which read it.
    rusqlite::Connection::open(&path).unwrap().execute("DELETE FROM meta WHERE key = 'reader'", []).unwrap();
    let library = Library::open(&path).unwrap();
    assert_eq!(said(&library, &feed), None, "so the feed is asked for whole, and read again");
    assert_eq!(library.feed(&feed).unwrap().fetched, None, "and is due at once");
    drop(library);
    let _ = std::fs::remove_dir_all(&dir);
}
