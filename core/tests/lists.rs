//! Lists that are followed, not copied (SPEC.md §6.1).

use foolscap_core::library::Library;
use foolscap_core::opml::{self, Item};

const INDEX: &str = include_str!("lists/index.opml");
const HISTORY: &str = include_str!("lists/history.opml");
const INDEX_AT: &str = "https://index.example.org/lists/index.opml";
const HISTORY_AT: &str = "https://index.example.org/lists/podcasts/history.opml";

#[test]
fn a_list_names_feeds_and_other_lists_under_headings() {
    let index = opml::read_list(INDEX, INDEX_AT).unwrap();
    assert_eq!(index.title, "The open index");
    assert_eq!(index.keeper.as_deref(), Some("People who use Foolscap"));
    let named: Vec<(&str, &str, bool, Option<&str>)> =
        index.items.iter().map(|i| (i.title.as_str(), i.address.as_str(), i.list, i.under.as_deref())).collect();
    assert_eq!(
        named,
        [
            // Named by a path alone: found beside the list that names it.
            ("History", HISTORY_AT, true, Some("Podcasts, by subject")),
            ("Languages", "https://index.example.org/lists/languages.opml", true, Some("Podcasts, by subject")),
            ("Blogs: Arts", "https://directory.example.net/feeds/arts.xml", true, Some("Kept by others")),
            // A link to a page is not a list, and is left out.
        ]
    );
    assert_eq!(index.items[0].about.as_deref(), Some("Long looks back."));

    // A directory's own file, wrapped in something else, with a repeat and
    // an address that is not on the web.
    let history = opml::read_list(HISTORY, HISTORY_AT).unwrap();
    assert_eq!(history.title, "History");
    assert_eq!(history.keeper, None);
    assert_eq!(history.items.iter().map(|i| i.title.as_str()).collect::<Vec<_>>(), ["The Long View", "A Longer View", "Clocks & Calendars"]);
    assert_eq!(
        history.items[0],
        Item {
            title: "The Long View".into(),
            address: "https://longview.example.org/feed".into(),
            site: Some("https://longview.example.org/".into()),
            about: Some("How things came to be the way they are.".into()),
            // A picture named by a path alone is beside the list, as a list is.
            picture: Some("https://index.example.org/cover.png".into()),
            list: false,
            under: None,
        }
    );

    // A feed is not a list, and says so in plain words.
    let wrong = opml::read_list("<rss><channel><title>A feed</title></channel></rss>", HISTORY_AT).unwrap_err();
    assert_eq!(wrong.0, "that address does not hold a list of feeds");
}

#[test]
fn a_followed_list_shows_what_its_keeper_added_and_dropped() {
    let mut library = Library::in_memory().unwrap();
    let id = library.follow_list(HISTORY_AT).unwrap();
    // Followed, and not yet fetched: it is there, under its address.
    let lists = library.followed_lists().unwrap();
    assert_eq!((lists.len(), lists[0].title.as_str(), lists[0].count), (1, HISTORY_AT, 0));

    let first = opml::read_list(HISTORY, HISTORY_AT).unwrap();
    library.store_list(HISTORY_AT, &first, 1000).unwrap();
    let list = library.list(&id).unwrap().unwrap();
    // What it held when first fetched is not news.
    assert_eq!((list.title.as_str(), list.count, list.new, list.followed), ("History", 3, 0, true));
    // Following a list follows nothing in it.
    assert!(library.feeds().unwrap().is_empty());

    // The keeper adds one and drops one.
    let later = HISTORY
        .replace("<outline text=\"Clocks &amp; Calendars\"", "<outline text=\"Half Past\" type=\"rss\" xmlUrl=\"https://halfpast.example.org/feed\"/><outline text=\"Clocks &amp; Calendars\"")
        .replace("https://longer.example.org/rss", "");
    library.store_list(HISTORY_AT, &opml::read_list(&later, HISTORY_AT).unwrap(), 2000).unwrap();
    let list = library.list(&id).unwrap().unwrap();
    assert_eq!((list.count, list.new), (3, 1));
    let names: Vec<(String, bool, bool)> = library.list_names(&id).unwrap().into_iter().map(|n| (n.title, n.new, n.gone)).collect();
    assert_eq!(
        names,
        [
            ("The Long View".to_string(), false, false),
            ("Half Past".to_string(), true, false),
            ("Clocks & Calendars".to_string(), false, false),
            ("A Longer View".to_string(), false, true),
        ]
    );
    let added = library.lists_added().unwrap();
    assert_eq!((added.len(), added[0].named.title.as_str(), added[0].list_title.as_str()), (1, "Half Past", "History"));

    // Once looked at, it is no longer news.
    library.list_looked(&id, 2500).unwrap();
    assert_eq!(library.list(&id).unwrap().unwrap().new, 0);
    assert!(library.lists_added().unwrap().is_empty());

    // What was dropped and comes back is there again.
    library.store_list(HISTORY_AT, &first, 3000).unwrap();
    let gone: Vec<String> = library.list_names(&id).unwrap().into_iter().filter(|n| n.gone).map(|n| n.title).collect();
    assert_eq!(gone, ["Half Past"]);

    // A fetch that fails keeps what was there.
    library.note_list_problem(HISTORY_AT, "could not reach the site").unwrap();
    let list = library.list(&id).unwrap().unwrap();
    assert_eq!((list.count, list.problem.as_deref()), (3, Some("could not reach the site")));

    // Stopping keeps nothing on the list of lists.
    library.unfollow_list(&id).unwrap();
    assert!(library.followed_lists().unwrap().is_empty());
    assert!(library.follow_list("not an address").is_err());
}

#[test]
fn a_name_is_looked_for_in_the_lists_kept_here() {
    let mut library = Library::in_memory().unwrap();
    // The index is followed; a list it points to was only opened.
    library.follow_list(INDEX_AT).unwrap();
    library.store_list(INDEX_AT, &opml::read_list(INDEX, INDEX_AT).unwrap(), 1000).unwrap();
    library.store_list(HISTORY_AT, &opml::read_list(HISTORY, HISTORY_AT).unwrap(), 1000).unwrap();

    let found = |words: &str| -> Vec<String> { library.find_in_lists(words).unwrap().into_iter().map(|f| f.named.title).collect() };
    // Any case, words in any order, and a name before a mention.
    assert_eq!(found("view THE"), ["The Long View"]);
    assert_eq!(found("LONGER"), ["A Longer View"]);
    assert_eq!(found("time"), ["Clocks & Calendars"]);
    assert_eq!(found("view"), ["A Longer View", "The Long View"]);
    // Lists themselves are not feeds to follow.
    assert!(found("languages").is_empty());
    assert!(found("  ").is_empty());
    let one = &library.find_in_lists("clocks").unwrap()[0];
    assert_eq!((one.list_title.as_str(), one.named.address.as_str()), ("History", "https://clocks.example.org/feed.xml"));
}

#[test]
fn following_a_list_is_yours_and_reaches_your_other_devices() {
    let mut here = Library::in_memory().unwrap();
    let mut there = Library::in_memory().unwrap();
    here.follow_list(HISTORY_AT).unwrap();
    let ops = here.store().ops_beyond(&there.store().levels().unwrap()).unwrap();
    there.store_mut().receive(ops).unwrap();
    // The other device knows the list is followed, and fetches it itself.
    let lists = there.followed_lists().unwrap();
    assert_eq!((lists.len(), lists[0].address.as_str(), lists[0].fetched), (1, HISTORY_AT, None));
    assert_eq!(there.lists_due(i64::MAX).unwrap(), [HISTORY_AT]);
}

#[test]
fn a_catalogue_is_too_long_to_be_a_list() {
    let many: String = (0..2100).map(|n| format!("<outline text=\"Feed {n}\" xmlUrl=\"https://example.org/{n}.xml\"/>")).collect();
    let file = opml::read_list(&format!("<opml><body>{many}</body></opml>"), "https://example.org/all.opml").unwrap();
    assert_eq!((file.items.len(), file.more), (2000, 100));
}

#[test]
fn a_shelf_is_saved_as_a_list_that_can_be_followed() {
    let mut library = Library::in_memory().unwrap();
    let address = "https://example.org/arabic/feed.xml";
    let id = library.subscribe(address, "study").unwrap();
    let parsed = foolscap_core::feed::parse(include_bytes!("feeds/podcast.xml"), address).unwrap();
    library.store_fetched(&id, &parsed, None, None).unwrap();
    library.subscribe("https://elsewhere.example.net/feed", "news").unwrap();

    let (text, count) = opml::shelf_list(&library, "study", "Arabic for learners", "Ada & co").unwrap();
    assert_eq!(count, 1);
    // What was saved reads back as a list, with only that shelf on it.
    let list = opml::read_list(&text, "https://ada.example.net/arabic.opml").unwrap();
    assert_eq!((list.title.as_str(), list.keeper.as_deref()), ("Arabic for learners", Some("Ada & co")));
    assert_eq!(list.items.len(), 1);
    assert_eq!((list.items[0].title.as_str(), list.items[0].address.as_str()), (parsed.title.as_str(), address));
    assert!(list.items[0].about.as_deref().is_some_and(|a| !a.is_empty() && a.chars().count() <= 200));

    // With no name given it is called what the shelf is, and names no keeper.
    let (text, _) = opml::shelf_list(&library, "study", " ", "").unwrap();
    let list = opml::read_list(&text, "https://ada.example.net/arabic.opml").unwrap();
    assert_eq!((list.title.as_str(), list.keeper), ("Study", None));
    assert!(opml::shelf_list(&library, "no-such-shelf", "", "").is_err());
}

#[test]
fn a_picture_is_kept_and_that_there_was_none_is_believed_for_a_day() {
    let mut library = Library::in_memory().unwrap();
    assert_eq!(library.art("a", 1_000_000).unwrap(), None);
    library.store_art("a", Some(b"png"), 1_000_000).unwrap();
    library.store_art("b", None, 1_000_000).unwrap();
    // Kept for good once there is one.
    assert_eq!(library.art("a", 9_000_000).unwrap(), Some(Some(b"png".to_vec())));
    // None: not asked again that day, asked again after.
    assert_eq!(library.art("b", 1_000_100).unwrap(), Some(None));
    assert_eq!(library.art("b", 1_000_000 + 86_401).unwrap(), None);
}
