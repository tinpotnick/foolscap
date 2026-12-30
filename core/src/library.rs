//! Feeds, shelves and entries as the interface sees them.
//!
//! Two kinds of data live here (SPEC.md §7.1). What is yours (what you
//! follow, your shelves, what you have heard) goes through the `Store` as
//! numbered changes. What is fetched (feed contents) is kept beside it in
//! plain tables and can always be fetched again.

use crate::feed::Parsed;
use crate::store::{Body, Store};
use crate::{err, now, random_id, short_hash, Result};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

// ---- Shelves ----------------------------------------------------------

/// What happens to an entry once it has been heard or read to the end.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Finished {
    /// It leaves the shelf. News.
    #[default]
    Goes,
    /// It stays for a few days (`finished_days`), then goes: long enough
    /// to find again the thing read yesterday.
    StaysAWhile,
    /// It stays, to come back to.
    Stays,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Show {
    /// Everything on the shelf in one list.
    #[default]
    List,
    /// Each feed, with the one entry that is next (SPEC.md §4).
    ByFeed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Order {
    #[default]
    Newest,
    Oldest,
    /// As arranged by hand. Arranging is not built; shown oldest first.
    ByHand,
}

/// Where a finished entry starts when played again.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Restart {
    #[default]
    Beginning,
    WhereStopped,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Repeat {
    #[default]
    Off,
    One,
    /// The next of the same feed, in the shelf's order.
    Feed,
    Shelf,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Download {
    /// The next few of each feed (`download_count`): the first not yet
    /// finished, in the shelf's order. Newest where the shelf is newest
    /// first; the next lessons where it is oldest first.
    #[default]
    #[serde(alias = "newest")]
    Next,
    Everything,
    WhenAsked,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Remove {
    /// As soon as it is finished.
    #[default]
    AfterFinishing,
    /// `remove_days` days after it is finished.
    AfterDays,
    Never,
}

/// Pictures in articles are fetched from their own sites, which tells
/// those sites the article was opened.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Pictures {
    /// Leave them out and offer to show them, article by article.
    #[default]
    Ask,
    Show,
    LeaveOut,
}

/// A shelf: a name, and how what is on it is treated (SPEC.md §4).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default, rename_all = "kebab-case")]
pub struct Shelf {
    #[serde(skip)]
    pub id: String,
    pub name: String,
    pub finished: Finished,
    /// How many days a finished entry stays, where it stays a while.
    pub finished_days: u32,
    pub order: Order,
    pub restart: Restart,
    pub repeat: Repeat,
    pub speed: f64,
    /// Seconds.
    pub skip_back: u32,
    pub skip_forward: u32,
    pub download: Download,
    pub download_count: u32,
    pub remove: Remove,
    pub remove_days: u32,
    /// Whether new entries here count towards "unread".
    pub count_new: bool,
    pub pictures: Pictures,
    #[serde(default)]
    pub show: Show,
}

impl Default for Shelf {
    fn default() -> Self {
        Shelf {
            id: String::new(),
            name: String::new(),
            finished: Finished::Goes,
            finished_days: 7,
            order: Order::Newest,
            restart: Restart::Beginning,
            repeat: Repeat::Off,
            speed: 1.0,
            skip_back: 10,
            skip_forward: 30,
            download: Download::Next,
            download_count: 3,
            remove: Remove::AfterFinishing,
            remove_days: 30,
            count_new: true,
            pictures: Pictures::Ask,
            show: Show::List,
        }
    }
}

impl Shelf {
    /// The three every device starts with. They are not recorded as
    /// changes: they are simply there, under fixed ids, and only what
    /// someone alters is recorded. So a second device joining later brings
    /// no "first run" writes that could undo an alteration made here.
    fn starters() -> Vec<Shelf> {
        vec![
            Shelf { id: "news".into(), name: "News".into(), ..Shelf::default() },
            Shelf {
                id: "keep".into(),
                name: "Keep".into(),
                finished: Finished::Stays,
                show: Show::ByFeed,
                download: Download::WhenAsked,
                remove: Remove::Never,
                count_new: false,
                ..Shelf::default()
            },
            Shelf {
                id: "study".into(),
                name: "Study".into(),
                finished: Finished::Stays,
                order: Order::Oldest,
                repeat: Repeat::One,
                speed: 0.8,
                skip_back: 5,
                skip_forward: 10,
                download: Download::Next,
                remove: Remove::Never,
                count_new: false,
                ..Shelf::default()
            },
        ]
    }

    fn settings(&self) -> serde_json::Map<String, Value> {
        match serde_json::to_value(self) {
            Ok(Value::Object(m)) => m,
            _ => serde_json::Map::new(),
        }
    }
}

// ---- Feeds and entries ------------------------------------------------

/// Something followed.
#[derive(Clone, Debug, PartialEq)]
pub struct Feed {
    pub id: String,
    pub address: String,
    pub shelf: String,
    pub title: String,
    pub site: Option<String>,
    /// What it says about itself, as the feed gives it (it may be HTML).
    pub description: Option<String>,
    pub author: Option<String>,
    /// When its cover was kept, if it has one: a new time means a new
    /// picture. The picture itself comes from `Library::cover`.
    pub cover: Option<i64>,
    /// When it was last fetched, in seconds since 1970.
    pub fetched: Option<i64>,
    /// Why the last fetch failed, if it did.
    pub problem: Option<String>,
    /// Entries published before this were there before the feed was
    /// followed. Seconds since 1970.
    pub since: Option<i64>,
    /// Its feed carries only the opening of each article, so the whole of
    /// each is fetched from the site. Yours, and synced.
    pub whole: bool,
}

/// One article or episode, with what you have done with it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Entry {
    pub key: String,
    pub feed: String,
    pub feed_title: String,
    /// The shelf it is on: where it was put by hand, else its feed's.
    pub shelf: String,
    /// Whether it was put on its shelf by hand, apart from its feed.
    pub kept: bool,
    pub title: String,
    pub published: Option<i64>,
    pub link: Option<String>,
    pub summary: Option<String>,
    pub content: Option<String>,
    pub audio: Option<String>,
    pub audio_kind: Option<String>,
    pub seconds: Option<i64>,
    /// Published before the feed was followed: part of its history, not
    /// something new. On a shelf where finished things go, these are out of
    /// the way with the finished ones.
    pub before: bool,
    /// Heard or read to the end, and not marked as new since.
    pub done: bool,
    /// Where playback stopped, in seconds.
    pub position: f64,
    /// How many times it has been finished, and when last.
    pub times: u32,
    pub last_finished: Option<i64>,
    /// The whole article as fetched from its site, where that was done.
    /// Only read with an entry's words, not for lists.
    pub whole: Option<String>,
    /// Whether the whole article is on this device.
    pub has_whole: bool,
    /// Pinned to the top of its shelf: something being worked on over a
    /// while. It stays put when finished, and stays on every device.
    pub pinned: bool,
    /// It is all on this device: an episode's audio, or an article's
    /// pictures as well as its words.
    pub downloaded: bool,
    /// A download was asked for by hand and has not arrived yet.
    pub asked: bool,
    /// Its download was tried and did not arrive; it is tried again later.
    pub stuck: bool,
}

pub enum Scope<'a> {
    Shelf(&'a str),
    Feed(&'a str),
}

pub struct Library {
    store: Store,
}

/// What was fetched about a feed, as it is kept.
#[derive(Default)]
struct FetchedFeed {
    title: Option<String>,
    site: Option<String>,
    description: Option<String>,
    author: Option<String>,
    fetched: Option<i64>,
    problem: Option<String>,
    cover: Option<i64>,
}

/// What fetching a feed's cover needs to know.
pub struct CoverWanted {
    pub image: Option<String>,
    pub site: Option<String>,
    pub address: String,
}

/// An article that could not be fetched whole is tried again after this
/// long, in seconds.
const WHOLE_TRY_AGAIN: i64 = 86400;

/// At most this many whole articles are fetched in one go, so that a site
/// is not leaned on.
const MOST_WHOLES_AT_ONCE: usize = 10;

/// A finished article's download stays this long, in seconds, where
/// finished episodes go at once.
const ARTICLE_STAYS: i64 = 86400;

/// A download that failed is tried again after this long, in seconds.
const DOWNLOAD_TRY_AGAIN: i64 = 3600;
/// One whose site could not be reached at all is tried again sooner:
/// most often it was the connection.
const DOWNLOAD_TRY_SOON: i64 = 600;

/// An episode to download.
#[derive(Debug, Clone, PartialEq)]
pub struct Wanted {
    pub key: String,
    /// Where its audio is. `None` for an article: what is wanted is its
    /// pictures, and they are named in its words.
    pub address: Option<String>,
    pub kind: Option<String>,
    /// For an article: whether its pictures are to come. Not where its
    /// shelf leaves pictures out, unless it was asked for by hand.
    pub pictures: bool,
    /// Asked for by hand, not by its shelf's rule.
    pub by_hand: bool,
}

/// A download on this device.
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    pub key: String,
    /// An episode's one file, or an article's pictures.
    pub files: Vec<String>,
    pub bytes: u64,
}

/// A clip: a bit cut out of an entry and kept, with a note (SPEC.md §5).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Clip {
    pub id: String,
    /// The entry it was cut from, which may since have left its feed.
    pub entry: String,
    pub feed: String,
    /// The entry's title and its feed's, kept with the clip.
    pub title: String,
    pub feed_title: String,
    pub link: Option<String>,
    /// For sound: the two points in the episode, in seconds.
    pub from: f64,
    pub to: f64,
    /// For words: the passage.
    pub passage: Option<String>,
    pub note: String,
    /// The headings it is under. They work as tags: several, or none.
    pub headings: Vec<String>,
    pub made: i64,
    /// The same, in thousandths of a second, for putting clips in order.
    pub made_ms: i64,
    /// Its own audio file on this device, once it has been cut.
    pub file: Option<String>,
}

impl Clip {
    pub fn is_sound(&self) -> bool {
        self.passage.is_none()
    }
}

/// The shortest stretch worth keeping, in seconds.
const SHORTEST_CLIP: f64 = 0.5;
/// The one thing that holds the line of what is to play next.
const LINE: &str = "line/next";

/// What stands in the file column for an article whose pictures are held.
const PICTURES: &str = "pictures";

/// What the shelves' rules say about downloads, as things stand.
#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    /// To download, most wanted first: what was asked for by hand, then
    /// shelf by shelf in each shelf's order.
    pub fetch: Vec<Wanted>,
    /// To remove now: finished and past its shelf's rule, or no longer
    /// anywhere on the shelves.
    pub remove: Vec<Held>,
    /// Still on the device though its shelf's rule no longer asks for it.
    /// These go, oldest first, only when room is needed.
    pub spare: Vec<Held>,
}

#[derive(Default, Clone)]
struct DownloadRow {
    file: Option<String>,
    bytes: u64,
    at: i64,
    asked: Option<i64>,
    refused: Option<i64>,
    tried: Option<i64>,
    failed: bool,
    /// It failed because its site could not be reached at all.
    unreached: bool,
}

/// A feed with no cover is asked again after this long, in seconds.
const COVER_TRY_AGAIN: i64 = 14 * 86400;

const CACHE: &str = "
CREATE TABLE IF NOT EXISTS fetched_feed (
    id TEXT PRIMARY KEY, title TEXT, site TEXT, description TEXT, image TEXT,
    fetched INTEGER, etag TEXT, modified TEXT, problem TEXT
);
CREATE TABLE IF NOT EXISTS fetched_entry (
    key TEXT PRIMARY KEY, feed TEXT NOT NULL, guid TEXT NOT NULL,
    title TEXT NOT NULL, published INTEGER, link TEXT, summary TEXT,
    content TEXT, audio TEXT, audio_kind TEXT, audio_bytes INTEGER,
    seconds INTEGER, first_seen INTEGER NOT NULL,
    whole TEXT, whole_tried INTEGER
);
CREATE INDEX IF NOT EXISTS fetched_entry_feed ON fetched_entry (feed);
CREATE TABLE IF NOT EXISTS fetched_download (
    key TEXT PRIMARY KEY, file TEXT, bytes INTEGER, at INTEGER,
    asked INTEGER, refused INTEGER, problem TEXT, tried INTEGER
);
CREATE TABLE IF NOT EXISTS fetched_picture (
    key TEXT NOT NULL, address TEXT NOT NULL, file TEXT NOT NULL,
    PRIMARY KEY (key, address)
);
CREATE TABLE IF NOT EXISTS clip_cut (
    id TEXT PRIMARY KEY, file TEXT NOT NULL, bytes INTEGER NOT NULL,
    from_at REAL NOT NULL, to_at REAL NOT NULL
);
CREATE TABLE IF NOT EXISTS this_device (name TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS fetched_cover (
    feed TEXT PRIMARY KEY, source TEXT, picture BLOB, tried INTEGER NOT NULL
);
";

/// How many of a feed's newest entries count as new when it is first
/// followed. The rest are its history.
const NEW_WHEN_FOLLOWED: usize = 3;

const ENTRY_COLUMNS: &str =
    "key, feed, title, published, link, summary, content, audio, audio_kind, seconds, whole, whole IS NOT NULL";

/// The same for a list, which shows no words: reading every entry's whole
/// text to draw a shelf of a thousand episodes is most of the wait.
const LIST_COLUMNS: &str =
    "key, feed, title, published, link, NULL, NULL, audio, audio_kind, seconds, NULL, whole IS NOT NULL";

/// Which way of reading feeds this is. Raised when a fault in reading is
/// mended, so that stores read the old way are read afresh, once.
/// 2: a web page that plays an episode is no longer taken for its sound.
const READER: i64 = 2;

impl Library {
    pub fn open(path: &Path) -> Result<Library> {
        Library::with(Store::open(path)?)
    }

    pub fn in_memory() -> Result<Library> {
        Library::with(Store::in_memory()?)
    }

    fn with(store: Store) -> Result<Library> {
        store.db.execute_batch(CACHE)?;
        store.db.execute_batch(crate::lists::CACHE)?;
        // Lists kept before it was noted whether one had ever come from
        // its own address. None is taken to have: the worst that follows
        // is that it is fetched again.
        if store.db.prepare("SELECT reached FROM fetched_list LIMIT 0").is_err() {
            store.db.execute_batch("ALTER TABLE fetched_list ADD COLUMN reached INTEGER")?;
        }
        // Lists kept before they could name a picture for each thing.
        if store.db.prepare("SELECT picture FROM fetched_list_item LIMIT 0").is_err() {
            store.db.execute_batch("ALTER TABLE fetched_list_item ADD COLUMN picture TEXT")?;
        }
        // Stores made before feeds had authors: add the column, and forget
        // what the servers said last time so each feed is read afresh.
        let has_author = store.db.prepare("SELECT author FROM fetched_feed LIMIT 0").is_ok();
        if !has_author {
            store.db.execute_batch(
                "ALTER TABLE fetched_feed ADD COLUMN author TEXT;
                 UPDATE fetched_feed SET etag = NULL, modified = NULL;",
            )?;
        }
        // Stores made before whole articles could be fetched.
        if store.db.prepare("SELECT whole FROM fetched_entry LIMIT 0").is_err() {
            store.db.execute_batch(
                "ALTER TABLE fetched_entry ADD COLUMN whole TEXT;
                 ALTER TABLE fetched_entry ADD COLUMN whole_tried INTEGER;",
            )?;
        }
        // How feeds are read has changed since this store's were last
        // read: forget what the servers said then, so that each is read
        // afresh and what was read wrongly is put right.
        let read_by: i64 = store
            .db
            .query_row("SELECT value FROM meta WHERE key = 'reader'", [], |r| r.get::<_, String>(0))
            .optional()?
            .and_then(|v| v.parse().ok())
            .unwrap_or(1);
        if read_by < READER {
            store.db.execute_batch("UPDATE fetched_feed SET etag = NULL, modified = NULL, fetched = NULL")?;
            store.db.execute("INSERT OR REPLACE INTO meta VALUES ('reader', ?1)", [READER.to_string()])?;
        }
        Ok(Library { store })
    }

    pub fn store(&self) -> &Store {
        &self.store
    }

    pub fn store_mut(&mut self) -> &mut Store {
        &mut self.store
    }

    // ---- Shelves ------------------------------------------------------

    pub fn shelves(&self) -> Result<Vec<Shelf>> {
        let mut recorded = self.store.things("shelf/")?;
        let mut out = Vec::new();
        let mut add = |mut shelf: Shelf, fields: Option<serde_json::Map<String, Value>>| {
            let fields = fields.unwrap_or_default();
            if fields.get("deleted") == Some(&Value::Bool(true)) {
                return;
            }
            // What was recorded, over what the shelf starts as.
            let mut settings = shelf.settings();
            settings.extend(fields);
            let id = std::mem::take(&mut shelf.id);
            let mut shelf: Shelf = serde_json::from_value(Value::Object(settings)).unwrap_or(shelf);
            if shelf.name.is_empty() {
                shelf.name = id.clone();
            }
            shelf.id = id;
            out.push(shelf);
        };
        for starter in Shelf::starters() {
            let fields = recorded.remove(&format!("shelf/{}", starter.id));
            add(starter, fields);
        }
        for (thing, fields) in recorded {
            add(Shelf { id: thing["shelf/".len()..].to_string(), ..Shelf::default() }, Some(fields));
        }
        // The starters first in their usual order, then the rest by name.
        let place = |s: &Shelf| ["news", "keep", "study"].iter().position(|x| *x == s.id).unwrap_or(3);
        out.sort_by(|a, b| place(a).cmp(&place(b)).then(a.name.to_lowercase().cmp(&b.name.to_lowercase())));
        Ok(out)
    }

    /// A shelf by its id or its name (capitals ignored).
    pub fn shelf(&self, wanted: &str) -> Result<Shelf> {
        let shelves = self.shelves()?;
        let lower = wanted.to_lowercase();
        match shelves.iter().find(|s| s.id == wanted).or(shelves.iter().find(|s| s.name.to_lowercase() == lower)) {
            Some(s) => Ok(s.clone()),
            None => err(format!(
                "there is no shelf called \"{wanted}\" (there are: {})",
                shelves.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", ")
            )),
        }
    }

    pub fn add_shelf(&mut self, name: &str) -> Result<Shelf> {
        let name = name.trim();
        if name.is_empty() {
            return err("a shelf needs a name");
        }
        if self.shelf(name).is_ok() {
            return err(format!("there is already a shelf called \"{name}\""));
        }
        let shelf = Shelf { id: random_id(), name: name.to_string(), ..Shelf::default() };
        self.write_shelf(&shelf)?;
        Ok(shelf)
    }

    fn write_shelf(&mut self, shelf: &Shelf) -> Result<()> {
        let thing = format!("shelf/{}", shelf.id);
        for (key, value) in shelf.settings() {
            self.store.set(&thing, &key, value)?;
        }
        self.store.set(&thing, "deleted", Value::Bool(false))
    }

    /// The names of a shelf's settings, for showing and for checking.
    pub fn shelf_settings(shelf: &Shelf) -> Vec<(String, String)> {
        shelf
            .settings()
            .into_iter()
            .map(|(k, v)| (k, v.as_str().map(str::to_string).unwrap_or_else(|| v.to_string())))
            .collect()
    }

    /// Change one setting of a shelf, by name, from words as typed.
    pub fn set_shelf(&mut self, shelf_id: &str, setting: &str, value: &str) -> Result<()> {
        let shelf = self.shelf(shelf_id)?;
        let mut settings = shelf.settings();
        let Some(old) = settings.get(setting) else {
            return err(format!(
                "a shelf has no setting called \"{setting}\" (it has: {})",
                settings.keys().cloned().collect::<Vec<_>>().join(", ")
            ));
        };
        let new = match old {
            Value::String(_) => Value::String(value.trim().to_string()),
            Value::Bool(_) => match value.trim().to_lowercase().as_str() {
                "yes" | "true" | "on" => Value::Bool(true),
                "no" | "false" | "off" => Value::Bool(false),
                _ => return err(format!("\"{setting}\" is yes or no")),
            },
            _ => match serde_json::from_str::<Value>(value.trim()) {
                Ok(v @ Value::Number(_)) => v,
                _ => return err(format!("\"{setting}\" is a number")),
            },
        };
        settings.insert(setting.to_string(), new.clone());
        // Let the types say whether the value is one of the choices.
        if let Err(e) = serde_json::from_value::<Shelf>(Value::Object(settings)) {
            let text = e.to_string();
            let choices = text.split("expected ").nth(1).map(|c| c.split(" at line").next().unwrap_or(c));
            return err(match choices {
                Some(c) => format!("\"{value}\" is not a choice for \"{setting}\"; it can be {c}"),
                None => format!("\"{value}\" is not a choice for \"{setting}\""),
            });
        }
        if setting == "name" {
            if value.trim().is_empty() {
                return err("a shelf needs a name");
            }
            if self.shelf(value.trim()).is_ok_and(|other| other.id != shelf.id) {
                return err(format!("there is already a shelf called \"{}\"", value.trim()));
            }
        }
        if setting == "speed" && !new.as_f64().is_some_and(|s| (0.25..=4.0).contains(&s)) {
            return err("speed is between 0.25 and 4");
        }
        self.store.set(&format!("shelf/{}", shelf.id), setting, new)
    }

    /// Remove a shelf. Refused while anything is on it.
    pub fn remove_shelf(&mut self, shelf_id: &str) -> Result<()> {
        let shelf = self.shelf(shelf_id)?;
        if self.feeds()?.iter().any(|f| f.shelf == shelf.id) || !self.kept_on(&shelf.id)?.is_empty() {
            return err(format!("\"{}\" still has things on it; move them first", shelf.name));
        }
        self.store.set(&format!("shelf/{}", shelf.id), "deleted", Value::Bool(true))
    }

    // ---- Feeds --------------------------------------------------------

    /// A feed's id comes from its address, so two devices that follow the
    /// same address hold one feed between them, not two.
    pub fn feed_id(address: &str) -> String {
        short_hash(&[address.trim()])
    }

    /// Follow a feed, on a shelf. Following one already followed leaves it
    /// where it is.
    pub fn subscribe(&mut self, address: &str, shelf_id: &str) -> Result<String> {
        let address = address.trim();
        let shelf = self.shelf(shelf_id)?;
        let id = Library::feed_id(address);
        let thing = format!("feed/{id}");
        let followed = self.store.get(&thing, "address")?.is_some()
            && self.store.get(&thing, "deleted")? != Some(Value::Bool(true));
        if !followed {
            self.store.set(&thing, "address", json!(address))?;
            self.store.set(&thing, "shelf", json!(shelf.id))?;
            self.store.set(&thing, "deleted", Value::Bool(false))?;
        }
        Ok(id)
    }

    pub fn unsubscribe(&mut self, feed_id: &str) -> Result<()> {
        let feed = self.feed(feed_id)?;
        self.store.set(&format!("feed/{}", feed.id), "deleted", Value::Bool(true))?;
        // What was fetched goes; entries kept by hand carry their own details.
        self.store.db.execute("DELETE FROM fetched_entry WHERE feed = ?1", [&feed.id])?;
        self.store.db.execute("DELETE FROM fetched_feed WHERE id = ?1", [&feed.id])?;
        self.store.db.execute("DELETE FROM fetched_cover WHERE feed = ?1", [&feed.id])?;
        Ok(())
    }

    pub fn move_feed(&mut self, feed_id: &str, shelf_id: &str) -> Result<()> {
        let feed = self.feed(feed_id)?;
        let shelf = self.shelf(shelf_id)?;
        self.store.set(&format!("feed/{}", feed.id), "shelf", json!(shelf.id))
    }

    /// A name to show until the feed has been fetched (from an OPML file).
    pub fn suggest_title(&mut self, feed_id: &str, title: &str) -> Result<()> {
        if title.trim().is_empty() {
            return Ok(());
        }
        self.store.db.execute(
            "INSERT INTO fetched_feed (id, title) VALUES (?1, ?2) ON CONFLICT (id) DO NOTHING",
            params![feed_id, title.trim()],
        )?;
        Ok(())
    }

    pub fn feeds(&self) -> Result<Vec<Feed>> {
        let shelves: HashSet<String> = self.shelves()?.into_iter().map(|s| s.id).collect();
        let mut out = Vec::new();
        for (thing, fields) in self.store.things("feed/")? {
            if fields.get("deleted") == Some(&Value::Bool(true)) {
                continue;
            }
            let Some(address) = fields.get("address").and_then(Value::as_str) else { continue };
            let id = thing["feed/".len()..].to_string();
            let fetched: Option<FetchedFeed> = self
                .store
                .db
                .query_row(
                    "SELECT title, site, description, author, fetched, problem,
                       (SELECT tried FROM fetched_cover WHERE feed = fetched_feed.id AND picture IS NOT NULL)
                     FROM fetched_feed WHERE id = ?1",
                    [&id],
                    |r| {
                        Ok(FetchedFeed {
                            title: r.get(0)?,
                            site: r.get(1)?,
                            description: r.get(2)?,
                            author: r.get(3)?,
                            fetched: r.get(4)?,
                            problem: r.get(5)?,
                            cover: r.get(6)?,
                        })
                    },
                )
                .optional()?;
            let fetched = fetched.unwrap_or_default();
            // A feed whose shelf has gone (removed on another device) is
            // shown on News sooner than lost.
            let shelf = fields.get("shelf").and_then(Value::as_str).unwrap_or("news");
            out.push(Feed {
                shelf: if shelves.contains(shelf) { shelf.to_string() } else { "news".to_string() },
                title: fetched.title.filter(|t| !t.is_empty()).unwrap_or_else(|| address.to_string()),
                address: address.to_string(),
                site: fetched.site,
                description: fetched.description.filter(|d| !d.trim().is_empty()),
                author: fetched.author.filter(|a| !a.trim().is_empty()),
                cover: fetched.cover,
                fetched: fetched.fetched,
                problem: fetched.problem,
                since: fields.get("since").and_then(Value::as_i64),
                whole: fields.get("whole") == Some(&Value::Bool(true)),
                id,
            });
        }
        out.sort_by_key(|f| f.title.to_lowercase());
        Ok(out)
    }

    /// A feed by its id, the start of its id, or part of its title.
    pub fn feed(&self, wanted: &str) -> Result<Feed> {
        let feeds = self.feeds()?;
        let lower = wanted.to_lowercase();
        let mut found: Vec<&Feed> = feeds.iter().filter(|f| f.id.starts_with(wanted)).collect();
        if found.is_empty() {
            found = feeds.iter().filter(|f| f.title.to_lowercase() == lower).collect();
        }
        if found.is_empty() {
            found = feeds.iter().filter(|f| f.title.to_lowercase().contains(&lower)).collect();
        }
        match found.as_slice() {
            [one] => Ok((*one).clone()),
            [] => err(format!("nothing followed matches \"{wanted}\"")),
            many => err(format!(
                "\"{wanted}\" matches more than one: {}",
                many.iter().map(|f| f.title.as_str()).collect::<Vec<_>>().join(", ")
            )),
        }
    }

    /// What a fetch needs: the address, and what the server said last time.
    pub fn fetch_details(&self, feed_id: &str) -> Result<(String, Option<String>, Option<String>)> {
        let feed = self.feed(feed_id)?;
        let seen: Option<(Option<String>, Option<String>)> = self
            .store
            .db
            .query_row("SELECT etag, modified FROM fetched_feed WHERE id = ?1", [&feed.id], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .optional()?;
        let (etag, modified) = seen.unwrap_or_default();
        Ok((feed.address, etag, modified))
    }

    /// Keep what a fetch brought. Returns how many entries are new.
    pub fn store_fetched(
        &mut self,
        feed_id: &str,
        parsed: &Parsed,
        etag: Option<&str>,
        modified: Option<&str>,
    ) -> Result<usize> {
        let tx = self.store.db.transaction()?;
        tx.execute(
            "INSERT INTO fetched_feed (id, title, site, description, image, fetched, etag, modified, problem, author)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL, ?9)
             ON CONFLICT (id) DO UPDATE SET
               title = CASE WHEN excluded.title = '' THEN title ELSE excluded.title END,
               site = excluded.site, description = excluded.description, image = excluded.image,
               author = excluded.author,
               fetched = excluded.fetched, etag = excluded.etag, modified = excluded.modified,
               problem = NULL",
            params![
                feed_id, parsed.title, parsed.site, parsed.description, parsed.image, now(), etag, modified,
                parsed.author
            ],
        )?;
        let mut new = 0;
        for e in &parsed.entries {
            let key = short_hash(&[feed_id, &e.id]);
            let audio = e.audio.as_ref();
            new += tx.execute(
                "INSERT INTO fetched_entry
                 (key, feed, guid, title, published, link, summary, content, audio, audio_kind, audio_bytes, seconds, first_seen)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
                 ON CONFLICT (key) DO NOTHING",
                params![
                    key, feed_id, e.id, e.title, e.published, e.link, e.summary, e.content,
                    audio.map(|a| &a.address), audio.and_then(|a| a.kind.as_ref()),
                    audio.and_then(|a| a.bytes), audio.and_then(|a| a.seconds), now()
                ],
            )?;
            // Publishers correct titles and move audio; follow them.
            tx.execute(
                "UPDATE fetched_entry SET title = ?2, published = ?3, link = ?4, summary = ?5,
                   content = ?6, audio = ?7, audio_kind = ?8, audio_bytes = ?9, seconds = ?10
                 WHERE key = ?1",
                params![
                    key, e.title, e.published, e.link, e.summary, e.content,
                    audio.map(|a| &a.address), audio.and_then(|a| a.kind.as_ref()),
                    audio.and_then(|a| a.bytes), audio.and_then(|a| a.seconds)
                ],
            )?;
        }
        tx.commit()?;
        // The first fetch settles what was already there when the feed was
        // followed: all but the newest few. Recorded as a change, so every
        // device draws the line in the same place.
        let thing = format!("feed/{feed_id}");
        if self.store.get(&thing, "since")?.is_none() {
            let mut dates: Vec<i64> = parsed.entries.iter().filter_map(|e| e.published).collect();
            dates.sort_unstable_by(|a, b| b.cmp(a));
            let since = dates.get(NEW_WHEN_FOLLOWED - 1).or(dates.last()).copied().unwrap_or(0);
            self.store.set(&thing, "since", json!(since))?;
        }
        Ok(new)
    }

    /// Note that a fetch found nothing new (`None`) or failed (why).
    pub fn note_fetched(&mut self, feed_id: &str, problem: Option<&str>) -> Result<()> {
        self.store.db.execute(
            "INSERT INTO fetched_feed (id, fetched, problem) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET
               fetched = CASE WHEN ?3 IS NULL THEN ?2 ELSE fetched END, problem = ?3",
            params![feed_id, now(), problem],
        )?;
        Ok(())
    }

    // ---- Covers -------------------------------------------------------

    /// Whether a feed's cover should be fetched: it has never been tried,
    /// the feed now names a different picture, or none was found and it is
    /// a while since. `None` means leave it be.
    pub fn cover_wanted(&self, feed_id: &str) -> Result<Option<CoverWanted>> {
        let feed = self.feed(feed_id)?;
        let image: Option<String> = self
            .store
            .db
            .query_row("SELECT image FROM fetched_feed WHERE id = ?1", [&feed.id], |r| r.get(0))
            .optional()?
            .flatten();
        let had: Option<(Option<String>, bool, i64)> = self
            .store
            .db
            .query_row(
                "SELECT source, picture IS NOT NULL, tried FROM fetched_cover WHERE feed = ?1",
                [&feed.id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let wanted = match had {
            None => true,
            Some((source, has, tried)) => source != image || (!has && now() - tried > COVER_TRY_AGAIN),
        };
        Ok(wanted.then_some(CoverWanted { image, site: feed.site, address: feed.address }))
    }

    /// Keep a feed's cover, or note that none was found. `source` is the
    /// picture the feed named when it was tried.
    pub fn store_cover(&mut self, feed_id: &str, source: Option<&str>, picture: Option<&[u8]>) -> Result<()> {
        self.store.db.execute(
            "INSERT INTO fetched_cover (feed, source, picture, tried) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (feed) DO UPDATE SET
               source = excluded.source, tried = excluded.tried,
               picture = COALESCE(excluded.picture, picture)",
            params![feed_id, source, picture, now()],
        )?;
        Ok(())
    }

    /// A feed's cover as kept: a small PNG.
    pub fn cover(&self, feed_id: &str) -> Result<Option<Vec<u8>>> {
        Ok(self
            .store
            .db
            .query_row("SELECT picture FROM fetched_cover WHERE feed = ?1", [feed_id], |r| r.get(0))
            .optional()?
            .flatten())
    }

    // ---- Whole articles -----------------------------------------------
    //
    // Many feeds carry only the opening of each article. The whole of it
    // can be fetched from the site and kept beside what the feed gave.

    /// Say whether a feed's articles are to be fetched whole from its site.
    pub fn set_feed_whole(&mut self, feed_id: &str, whole: bool) -> Result<()> {
        let feed = self.feed(feed_id)?;
        self.store.set(&format!("feed/{}", feed.id), "whole", Value::Bool(whole))
    }

    /// Keep the whole of an article, as picked out of its site's page.
    pub fn store_whole(&mut self, key: &str, article: &str) -> Result<()> {
        let changed = self.store.db.execute(
            "UPDATE fetched_entry SET whole = ?2, whole_tried = ?3 WHERE key = ?1",
            params![key, article, now()],
        )?;
        if changed == 0 {
            return err("that entry is no longer in its feed, so there is nowhere to keep it");
        }
        Ok(())
    }

    /// Note that the whole of an article could not be had, so it is left
    /// alone for a while.
    pub fn note_whole_failed(&mut self, key: &str) -> Result<()> {
        self.store.db.execute("UPDATE fetched_entry SET whole_tried = ?2 WHERE key = ?1", params![key, now()])?;
        Ok(())
    }

    /// Go back to what the feed gave.
    pub fn drop_whole(&mut self, key: &str) -> Result<()> {
        let e = self.entry(key)?;
        self.store.db.execute("UPDATE fetched_entry SET whole = NULL WHERE key = ?1", [&e.key])?;
        Ok(())
    }

    /// Articles to fetch whole: in feeds set so, what is new (not finished,
    /// not part of the feed's history) or pinned, and not tried lately.
    /// Each with the address of its page; a few at a time.
    pub fn wholes_wanted(&self) -> Result<Vec<(String, String)>> {
        let mut out = Vec::new();
        for feed in self.feeds()?.into_iter().filter(|f| f.whole) {
            let tried: HashMap<String, i64> = {
                let mut q = self.store.db.prepare_cached(
                    "SELECT key, whole_tried FROM fetched_entry WHERE feed = ?1 AND whole_tried IS NOT NULL",
                )?;
                let rows = q.query_map([&feed.id], |r| Ok((r.get(0)?, r.get(1)?)))?;
                rows.collect::<std::result::Result<_, _>>()?
            };
            for e in self.entries(Scope::Feed(&feed.id), true)? {
                let lately = tried.get(&e.key).is_some_and(|at| now() - at < WHOLE_TRY_AGAIN);
                let wanted = e.pinned || (!e.done && !e.before);
                if let (Some(link), true) = (&e.link, e.audio.is_none() && !e.has_whole && wanted && !lately) {
                    out.push((e.key.clone(), link.clone()));
                }
            }
        }
        out.truncate(MOST_WHOLES_AT_ONCE);
        Ok(out)
    }

    // ---- Downloads ----------------------------------------------------
    //
    // An episode's audio kept on this device, so it plays with no
    // connection. Downloads belong to the device: none of this is synced.

    fn download_rows(&self) -> Result<HashMap<String, DownloadRow>> {
        let mut q = self.store.db.prepare_cached(
            "SELECT key, file, bytes, at, asked, refused, tried, problem IS NOT NULL, COALESCE(problem LIKE 'could not reach%', 0) FROM fetched_download",
        )?;
        let rows = q.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                DownloadRow {
                    file: r.get(1)?,
                    bytes: r.get::<_, Option<i64>>(2)?.unwrap_or(0).max(0) as u64,
                    at: r.get::<_, Option<i64>>(3)?.unwrap_or(0),
                    asked: r.get(4)?,
                    refused: r.get(5)?,
                    tried: r.get(6)?,
                    failed: r.get(7)?,
                    unreached: r.get(8)?,
                },
            ))
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// What should be downloaded and what should go, by each shelf's rules.
    pub fn download_plan(&self) -> Result<Plan> {
        let rows = self.download_rows()?;
        let time = now();
        let mut plan = Plan::default();
        let mut asked: Vec<(i64, Wanted)> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        // Episodes a clip still plays from: kept until the clip has audio
        // of its own.
        let clipped: HashSet<String> =
            self.clips()?.into_iter().filter(|c| c.is_sound() && c.file.is_none()).map(|c| c.entry).collect();
        // What is lined up to play next is wanted here, as if asked for.
        let lined: HashSet<String> = self.line_keys()?.into_iter().collect();
        for shelf in self.shelves()? {
            let mut taken: HashMap<String, u32> = HashMap::new();
            for e in self.entries(Scope::Shelf(&shelf.id), true)? {
                seen.insert(e.key.clone());
                let row = rows.get(&e.key).cloned().unwrap_or_default();
                // What is pinned is being worked on: it is wanted whatever
                // the shelf says, and is not let go.
                let held_for = e.pinned || clipped.contains(&e.key) || lined.contains(&e.key);
                let by_hand = row.asked.is_some() || held_for;
                // Does the shelf's rule cover it? One rule for episodes and
                // articles alike.
                let covered = match shelf.download {
                    Download::WhenAsked => false,
                    Download::Everything => true,
                    Download::Next => {
                        // History is out of the way where finished things go.
                        let history = e.before && shelf.finished != Finished::Stays;
                        let counts = !e.done && !history;
                        let so_far = taken.entry(e.feed.clone()).or_default();
                        if counts && *so_far < shelf.download_count {
                            *so_far += 1;
                            true
                        } else {
                            false
                        }
                    }
                };
                // Finished, and past what the shelf allows? Something asked
                // for by hand counts as finished only if finished since.
                let finished_at = e.last_finished.filter(|at| e.done && *at > row.asked.unwrap_or(0));
                let over = !held_for && match (finished_at, shelf.remove) {
                    (None, _) | (_, Remove::Never) => false,
                    // An article is finished by being opened: it is not
                    // taken away while it is being read.
                    (Some(at), Remove::AfterFinishing) => e.audio.is_some() || time - at >= ARTICLE_STAYS,
                    (Some(at), Remove::AfterDays) => time - at >= i64::from(shelf.remove_days) * 86400,
                };
                let held = match &row.file {
                    Some(file) => Some(Held { key: e.key.clone(), files: self.files_of(&e.key, file)?, bytes: row.bytes }),
                    None => None,
                };
                match held {
                    Some(held) if over => plan.remove.push(held),
                    Some(held) if !covered && !by_hand => plan.spare.push(held),
                    Some(_) => {}
                    None => {
                        let refused = row.refused.is_some() && !by_hand;
                        let wait = if row.unreached { DOWNLOAD_TRY_SOON } else { DOWNLOAD_TRY_AGAIN };
                        let lately = row.failed && row.tried.is_some_and(|t| time - t < wait);
                        if (covered || by_hand) && !over && !refused && !lately {
                            let want = Wanted {
                                key: e.key.clone(),
                                address: e.audio.clone(),
                                kind: e.audio_kind.clone(),
                                pictures: by_hand || shelf.pictures != Pictures::LeaveOut,
                                by_hand,
                            };
                            match row.asked {
                                Some(when) => asked.push((when, want)),
                                None => plan.fetch.push(want),
                            }
                        }
                    }
                }
            }
        }
        asked.sort_by_key(|(when, _)| *when);
        plan.fetch.splice(0..0, asked.into_iter().map(|(_, want)| want));
        // What is on the device but no longer on any shelf: its feed was
        // unfollowed, or the feed dropped it.
        for (key, row) in &rows {
            if let (Some(file), false) = (&row.file, seen.contains(key)) {
                plan.remove.push(Held { key: key.clone(), files: self.files_of(key, file)?, bytes: row.bytes });
            }
        }
        plan.remove.sort_by(|a, b| a.key.cmp(&b.key));
        plan.spare.sort_by_key(|h| (rows.get(&h.key).map_or(0, |r| r.at), h.key.clone()));
        Ok(plan)
    }

    /// The files a download is in: an episode's one, or an article's pictures.
    fn files_of(&self, key: &str, file: &str) -> Result<Vec<String>> {
        if file != PICTURES {
            return Ok(vec![file.to_string()]);
        }
        Ok(self.pictures(key)?.into_iter().map(|(_, file)| file).collect())
    }

    /// An article's pictures held on this device: the address each came
    /// from, and the file it is in.
    pub fn pictures(&self, key: &str) -> Result<Vec<(String, String)>> {
        let mut q = self.store.db.prepare_cached("SELECT address, file FROM fetched_picture WHERE key = ?1 ORDER BY file")?;
        let rows = q.query_map([key], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// Note that an article's pictures are now in files on this device.
    /// An article with no pictures is noted too: it is all here.
    pub fn note_pictures(&mut self, key: &str, pictures: &[(String, String)], bytes: u64) -> Result<()> {
        self.store.db.execute("DELETE FROM fetched_picture WHERE key = ?1", [key])?;
        for (address, file) in pictures {
            self.store.db.execute(
                "INSERT OR REPLACE INTO fetched_picture (key, address, file) VALUES (?1, ?2, ?3)",
                params![key, address, file],
            )?;
        }
        self.note_download(key, PICTURES, bytes)
    }

    /// Ask for an entry to be downloaded, whatever its shelf says: an
    /// episode's audio, or an article's pictures.
    pub fn ask_download(&mut self, key: &str) -> Result<()> {
        let e = self.entry(key)?;
        self.store.db.execute(
            "INSERT INTO fetched_download (key, asked) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET asked = excluded.asked, refused = NULL, problem = NULL, tried = NULL",
            params![e.key, now()],
        )?;
        Ok(())
    }

    /// Take an entry's download off this device by hand, and do not fetch
    /// it again unless asked. Gives the files to delete.
    pub fn refuse_download(&mut self, key: &str) -> Result<Vec<String>> {
        let e = self.entry(key)?;
        let file = match self.download_file(&e.key)? {
            Some(file) => self.files_of(&e.key, &file)?,
            None => Vec::new(),
        };
        self.store.db.execute("DELETE FROM fetched_picture WHERE key = ?1", [&e.key])?;
        self.store.db.execute(
            "INSERT INTO fetched_download (key, refused) VALUES (?1, ?2)
             ON CONFLICT (key) DO UPDATE SET
               refused = excluded.refused, asked = NULL, file = NULL, bytes = NULL, at = NULL, problem = NULL",
            params![e.key, now()],
        )?;
        Ok(file)
    }

    /// Note that an entry's audio is now in a file on this device.
    pub fn note_download(&mut self, key: &str, file: &str, bytes: u64) -> Result<()> {
        self.store.db.execute(
            "INSERT INTO fetched_download (key, file, bytes, at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (key) DO UPDATE SET
               file = excluded.file, bytes = excluded.bytes, at = excluded.at, problem = NULL, tried = NULL",
            params![key, file, bytes as i64, now()],
        )?;
        Ok(())
    }

    /// Note that a download failed, so it is left alone for a while.
    pub fn note_download_failed(&mut self, key: &str, problem: &str) -> Result<()> {
        self.store.db.execute(
            "INSERT INTO fetched_download (key, problem, tried) VALUES (?1, ?2, ?3)
             ON CONFLICT (key) DO UPDATE SET problem = excluded.problem, tried = excluded.tried",
            params![key, problem, now()],
        )?;
        Ok(())
    }

    /// Every episode whose sound is on this device, with its file.
    pub fn held_sound(&self) -> Result<Vec<Held>> {
        let mut query = self.store.db.prepare(
            "SELECT d.key, d.file, d.bytes FROM fetched_download d JOIN fetched_entry e ON e.key = d.key
             WHERE d.file IS NOT NULL AND e.audio IS NOT NULL",
        )?;
        let rows = query.query_map([], |r| {
            Ok(Held { key: r.get(0)?, files: vec![r.get(1)?], bytes: r.get::<_, Option<i64>>(2)?.unwrap_or(0) as u64 })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    /// Note that a download's file has been removed under its shelf's rule.
    /// What was asked for by hand is forgotten with it.
    pub fn note_download_removed(&mut self, key: &str) -> Result<()> {
        self.store.db.execute("DELETE FROM fetched_picture WHERE key = ?1", [key])?;
        self.store.db.execute(
            "UPDATE fetched_download SET file = NULL, bytes = NULL, at = NULL, asked = NULL WHERE key = ?1",
            [key],
        )?;
        self.store.db.execute(
            "DELETE FROM fetched_download WHERE key = ?1 AND refused IS NULL AND problem IS NULL",
            [key],
        )?;
        Ok(())
    }

    /// The name of the file an entry's audio is in, if it is on this device.
    pub fn download_file(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .store
            .db
            .query_row("SELECT file FROM fetched_download WHERE key = ?1", [key], |r| r.get(0))
            .optional()?
            .flatten())
    }

    /// How many downloads are on this device, and the bytes they take.
    pub fn downloads_held(&self) -> Result<(u64, u64)> {
        Ok(self.store.db.query_row(
            "SELECT count(*), coalesce(sum(bytes), 0) FROM fetched_download WHERE file IS NOT NULL",
            [],
            |r| Ok((r.get::<_, i64>(0)? as u64, r.get::<_, i64>(1)? as u64)),
        )?)
    }

    // ---- This device --------------------------------------------------
    //
    // Settings that are about the device, not the person: how often to
    // fetch, how much room downloads may take. Never synced.

    /// A setting of this device, or what it is until changed.
    pub fn device_setting(&self, name: &str) -> Result<f64> {
        let Some((_, start, _, _)) = DEVICE_SETTINGS.iter().find(|(n, ..)| *n == name) else {
            return err(format!("this device has no setting called \"{name}\""));
        };
        let set: Option<String> = self
            .store
            .db
            .query_row("SELECT value FROM this_device WHERE name = ?1", [name], |r| r.get(0))
            .optional()?;
        Ok(set.and_then(|v| v.parse().ok()).unwrap_or(*start))
    }

    /// Something this device keeps for itself and never shares: the key
    /// it holds with the person's other devices, and where they were last
    /// found (SPEC.md §8).
    pub fn local(&self, name: &str) -> Result<Option<String>> {
        Ok(self
            .store
            .db
            .query_row("SELECT value FROM this_device WHERE name = ?1", [name], |r| r.get(0))
            .optional()?)
    }

    /// Keep it, or with `None` forget it.
    pub fn set_local(&mut self, name: &str, value: Option<&str>) -> Result<()> {
        match value {
            Some(value) => self.store.db.execute(
                "INSERT INTO this_device (name, value) VALUES (?1, ?2) ON CONFLICT (name) DO UPDATE SET value = excluded.value",
                params![name, value],
            )?,
            None => self.store.db.execute("DELETE FROM this_device WHERE name = ?1", [name])?,
        };
        Ok(())
    }

    pub fn set_device_setting(&mut self, name: &str, value: &str) -> Result<()> {
        let Some((_, _, least, most)) = DEVICE_SETTINGS.iter().find(|(n, ..)| *n == name) else {
            return err(format!("this device has no setting called \"{name}\""));
        };
        let number: f64 = match value.trim().parse() {
            Ok(n) => n,
            Err(_) => return err(format!("\"{name}\" is a number")),
        };
        if !(*least..=*most).contains(&number) {
            return err(format!("\"{name}\" is between {least} and {most}"));
        }
        self.store.db.execute(
            "INSERT INTO this_device (name, value) VALUES (?1, ?2) ON CONFLICT (name) DO UPDATE SET value = excluded.value",
            params![name, number.to_string()],
        )?;
        Ok(())
    }

    // ---- Entries ------------------------------------------------------

    /// What is on a shelf or in a feed, by the shelf's rules: its order,
    /// and whether finished things have gone. `everything` shows finished
    /// things regardless.
    pub fn entries(&self, scope: Scope, everything: bool) -> Result<Vec<Entry>> {
        let feeds: HashMap<String, Feed> = self.feeds()?.into_iter().map(|f| (f.id.clone(), f)).collect();
        let states = self.store.things("entry/")?;
        let (shelf, mut out) = match scope {
            Scope::Feed(wanted) => {
                let feed = self.feed(wanted)?;
                let rows = self.fetched_where("feed = ?1", &feed.id, false)?;
                (self.shelf(&feed.shelf)?, rows)
            }
            Scope::Shelf(wanted) => {
                let shelf = self.shelf(wanted)?;
                let mut rows = Vec::new();
                for feed in feeds.values().filter(|f| f.shelf == shelf.id) {
                    rows.extend(self.fetched_where("feed = ?1", &feed.id, false)?);
                }
                // Then what was put here by hand.
                let have: HashSet<String> = rows.iter().map(|e| e.key.clone()).collect();
                for (key, kept) in self.kept_on(&shelf.id)? {
                    if have.contains(&key) {
                        continue;
                    }
                    match self.fetched_where("key = ?1", &key, false)?.pop() {
                        Some(e) => rows.push(e),
                        None => rows.push(entry_from_kept(&key, &kept)),
                    }
                }
                (shelf, rows)
            }
        };
        let downloads = self.download_rows()?;
        for e in &mut out {
            self.dress(e, &feeds, &states)?;
            mark_download(e, &downloads);
        }
        if let Scope::Shelf(_) = scope {
            // An entry kept on another shelf has left this one.
            out.retain(|e| e.shelf == shelf.id);
        }
        if !everything {
            match shelf.finished {
                Finished::Goes => out.retain(|e| e.pinned || (!e.done && !e.before)),
                Finished::StaysAWhile => {
                    let limit = i64::from(shelf.finished_days) * 86400;
                    let time = now();
                    out.retain(|e| {
                        e.pinned || (!e.before && (!e.done || e.last_finished.is_some_and(|at| time - at < limit)))
                    });
                }
                Finished::Stays => {}
            }
        }
        match shelf.order {
            Order::Newest => out.sort_by(|a, b| b.published.cmp(&a.published).then(a.key.cmp(&b.key))),
            Order::Oldest | Order::ByHand => out.sort_by(|a, b| {
                // Undated entries last, either way.
                a.published.is_none().cmp(&b.published.is_none()).then(a.published.cmp(&b.published)).then(a.key.cmp(&b.key))
            }),
        }
        // What is pinned comes first, in the same order among itself.
        out.sort_by_key(|e| !e.pinned);
        Ok(out)
    }

    /// One entry, by its key or the start of its key.
    pub fn entry(&self, wanted: &str) -> Result<Entry> {
        if wanted.is_empty() {
            return err("which entry?");
        }
        let mut found = self.fetched_where("key >= ?1 AND key < ?1 || 'g'", wanted, true)?;
        found.retain(|e| e.key.starts_with(wanted));
        let states = self.store.things("entry/")?;
        if found.is_empty() {
            for (thing, fields) in &states {
                let key = &thing["entry/".len()..];
                if key.starts_with(wanted) {
                    if let Some(kept) = fields.get("kept").filter(|k| k.is_object()) {
                        found.push(entry_from_kept(key, kept));
                    }
                }
            }
        }
        match found.len() {
            1 => {
                let feeds = self.feeds()?.into_iter().map(|f| (f.id.clone(), f)).collect();
                let mut e = found.remove(0);
                self.dress(&mut e, &feeds, &states)?;
                mark_download(&mut e, &self.download_rows()?);
                Ok(e)
            }
            0 => err(format!("no entry starts with \"{wanted}\"")),
            _ => err(format!("more than one entry starts with \"{wanted}\"; give more of it")),
        }
    }

    /// Add to a fetched entry what is yours: its shelf, whether it is
    /// finished, where it stopped, how often it has been heard.
    fn dress(
        &self,
        e: &mut Entry,
        feeds: &HashMap<String, Feed>,
        states: &BTreeMap<String, serde_json::Map<String, Value>>,
    ) -> Result<()> {
        let feed = feeds.get(&e.feed);
        if let Some(f) = feed {
            e.feed_title = f.title.clone();
        }
        let state = states.get(&format!("entry/{}", e.key));
        let kept_shelf = state
            .and_then(|s| s.get("kept"))
            .and_then(|k| k.get("shelf"))
            .and_then(Value::as_str)
            .filter(|s| self.shelf(s).is_ok());
        e.kept = kept_shelf.is_some();
        e.shelf = kept_shelf
            .map(str::to_string)
            .or(feed.map(|f| f.shelf.clone()))
            .unwrap_or_else(|| "news".to_string());
        // Something kept by hand, or begun, is no longer just history.
        e.pinned = state.and_then(|s| s.get("pinned")) == Some(&Value::Bool(true));
        let touched =
            e.kept || e.pinned || state.is_some_and(|s| s.contains_key("done") || s.contains_key("position"));
        e.before = !touched
            && matches!((e.published, feed.and_then(|f| f.since)), (Some(p), Some(since)) if p < since);
        e.done = state.and_then(|s| s.get("done")) == Some(&Value::Bool(true));
        e.position = state.and_then(|s| s.get("position")).and_then(Value::as_f64).unwrap_or(0.0);
        let (times, last) = self.store.heard(&e.key)?;
        e.times = times;
        e.last_finished = last;
        Ok(())
    }

    /// Fetched entries. `words` says whether their text is wanted too.
    fn fetched_where(&self, condition: &str, value: &str, words: bool) -> Result<Vec<Entry>> {
        let columns = if words { ENTRY_COLUMNS } else { LIST_COLUMNS };
        let mut q = self.store.db.prepare_cached(&format!("SELECT {columns} FROM fetched_entry WHERE {condition}"))?;
        let rows = q.query_map([value], |r| {
            Ok(Entry {
                key: r.get(0)?,
                feed: r.get(1)?,
                title: r.get(2)?,
                published: r.get(3)?,
                link: r.get(4)?,
                summary: r.get(5)?,
                content: r.get(6)?,
                audio: r.get(7)?,
                audio_kind: r.get(8)?,
                seconds: r.get(9)?,
                whole: r.get(10)?,
                has_whole: r.get(11)?,
                ..Entry::default()
            })
        })?;
        Ok(rows.collect::<std::result::Result<_, _>>()?)
    }

    /// Entries put on a shelf by hand: key → the details kept with them.
    fn kept_on(&self, shelf_id: &str) -> Result<Vec<(String, Value)>> {
        Ok(self
            .store
            .things("entry/")?
            .into_iter()
            .filter_map(|(thing, mut fields)| {
                let kept = fields.remove("kept")?;
                (kept.get("shelf").and_then(Value::as_str) == Some(shelf_id))
                    .then(|| (thing["entry/".len()..].to_string(), kept))
            })
            .collect())
    }

    /// Heard or read to the end. Counts once each time.
    pub fn finish(&mut self, key: &str) -> Result<()> {
        let e = self.entry(key)?;
        self.store.record(Body::Heard { entry: e.key })
    }

    /// Mark as new again. How often it has been heard is not forgotten.
    pub fn mark_new(&mut self, key: &str) -> Result<()> {
        let e = self.entry(key)?;
        let thing = format!("entry/{}", e.key);
        self.store.set(&thing, "done", Value::Bool(false))?;
        self.store.set(&thing, "position", json!(0.0))
    }

    /// Where playback stopped, in seconds.
    pub fn set_position(&mut self, key: &str, seconds: f64) -> Result<()> {
        let e = self.entry(key)?;
        self.store.set(&format!("entry/{}", e.key), "position", json!(seconds.max(0.0)))
    }

    /// Where to start playing an entry, by its shelf's rule: a finished one
    /// starts again or carries on from where it stopped.
    pub fn start_position(&self, key: &str) -> Result<f64> {
        let e = self.entry(key)?;
        let shelf = self.shelf(&e.shelf)?;
        Ok(if e.done && shelf.restart == Restart::Beginning { 0.0 } else { e.position })
    }

    // ---- Clips ----------------------------------------------------------

    fn new_clip(&mut self, key: &str, note: &str, headings: &[String], fields: Vec<(&str, Value)>) -> Result<String> {
        let e = self.entry(key)?;
        let id = random_id();
        let thing = format!("clip/{id}");
        let mut all = vec![
            ("entry", json!(e.key)),
            ("feed", json!(e.feed)),
            ("title", json!(e.title)),
            ("feed-title", json!(e.feed_title)),
            ("link", json!(e.link)),
            ("note", json!(note.trim())),
            ("headings", json!(tidy_headings(headings))),
            ("made", json!(now())),
            // Finer than a second, so that two kept together stay in order.
            ("made-ms", json!(millis())),
        ];
        all.extend(fields);
        for (field, value) in all {
            self.store.set(&thing, field, value)?;
        }
        Ok(id)
    }

    /// Keep a stretch of an episode. It is a marker at first, playing from
    /// the episode; its own audio is cut later.
    pub fn clip_sound(&mut self, key: &str, from: f64, to: f64, note: &str, headings: &[String]) -> Result<String> {
        if self.entry(key)?.audio.is_none() {
            return err("that has no sound to keep a bit of");
        }
        let from = from.max(0.0);
        if from.is_nan() || to.is_nan() || to - from < SHORTEST_CLIP {
            return err("that is too short to keep: let it play a little further first");
        }
        self.new_clip(key, note, headings, vec![("from", json!(from)), ("to", json!(to))])
    }

    /// Keep a passage of an article.
    pub fn clip_passage(&mut self, key: &str, passage: &str, note: &str, headings: &[String]) -> Result<String> {
        let passage = passage.split_whitespace().collect::<Vec<_>>().join(" ");
        if passage.is_empty() {
            return err("choose some words to keep first");
        }
        self.new_clip(key, note, headings, vec![("passage", json!(passage))])
    }

    /// Everything in the scrapbook, newest first.
    pub fn clips(&self) -> Result<Vec<Clip>> {
        let cut: HashMap<String, (String, f64, f64)> = {
            let mut q = self.store.db.prepare_cached("SELECT id, file, from_at, to_at FROM clip_cut")?;
            let rows = q.query_map([], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?, r.get(3)?))))?;
            rows.collect::<std::result::Result<_, _>>()?
        };
        let mut out = Vec::new();
        for (thing, f) in self.store.things("clip/")? {
            if f.get("deleted") == Some(&Value::Bool(true)) {
                continue;
            }
            let text = |name: &str| f.get(name).and_then(Value::as_str).unwrap_or("").to_string();
            let id = thing["clip/".len()..].to_string();
            let from = f.get("from").and_then(Value::as_f64).unwrap_or(0.0);
            let to = f.get("to").and_then(Value::as_f64).unwrap_or(0.0);
            // A cut made for other ends is no longer this clip.
            let file = cut.get(&id).filter(|(file, a, b)| !file.is_empty() && *a == from && *b == to).map(|c| c.0.clone());
            out.push(Clip {
                entry: text("entry"),
                feed: text("feed"),
                title: text("title"),
                feed_title: text("feed-title"),
                link: f.get("link").and_then(Value::as_str).map(str::to_string),
                from,
                to,
                passage: f.get("passage").and_then(Value::as_str).map(str::to_string),
                note: text("note"),
                headings: f
                    .get("headings")
                    .and_then(Value::as_array)
                    .map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect())
                    .unwrap_or_default(),
                made: f.get("made").and_then(Value::as_i64).unwrap_or(0),
                made_ms: f.get("made-ms").and_then(Value::as_i64).unwrap_or(0),
                file,
                id,
            });
        }
        out.sort_by(|a, b| b.made.cmp(&a.made).then(b.made_ms.cmp(&a.made_ms)).then(a.id.cmp(&b.id)));
        Ok(out)
    }

    pub fn clip(&self, id: &str) -> Result<Clip> {
        match self.clips()?.into_iter().find(|c| c.id == id) {
            Some(c) => Ok(c),
            None => err("that clip is not in the scrapbook any more"),
        }
    }

    /// Change a clip's note.
    pub fn set_clip_note(&mut self, id: &str, note: &str) -> Result<()> {
        let c = self.clip(id)?;
        self.store.set(&format!("clip/{}", c.id), "note", json!(note.trim()))
    }

    /// Say which headings a clip is under.
    pub fn set_clip_headings(&mut self, id: &str, headings: &[String]) -> Result<()> {
        let c = self.clip(id)?;
        self.store.set(&format!("clip/{}", c.id), "headings", json!(tidy_headings(headings)))
    }

    /// Move the ends of a stretch of sound. Its own audio is cut afresh.
    pub fn trim_clip(&mut self, id: &str, from: f64, to: f64) -> Result<()> {
        let c = self.clip(id)?;
        if !c.is_sound() {
            return err("that clip is words, and has no ends to move");
        }
        let from = from.max(0.0);
        if from.is_nan() || to.is_nan() || to - from < SHORTEST_CLIP {
            return err("that would leave too little to keep");
        }
        self.store.set(&format!("clip/{}", c.id), "from", json!(from))?;
        self.store.set(&format!("clip/{}", c.id), "to", json!(to))
    }

    /// Take a clip out of the scrapbook. Gives its audio file to delete,
    /// if it had one.
    pub fn remove_clip(&mut self, id: &str) -> Result<Option<String>> {
        let c = self.clip(id)?;
        self.store.set(&format!("clip/{}", c.id), "deleted", Value::Bool(true))?;
        let file: Option<String> = self
            .store
            .db
            .query_row("SELECT file FROM clip_cut WHERE id = ?1", [&c.id], |r| r.get(0))
            .optional()?;
        self.store.db.execute("DELETE FROM clip_cut WHERE id = ?1", [&c.id])?;
        Ok(file.filter(|f| !f.is_empty()))
    }

    /// The headings in use, with how many clips are under each, by name.
    pub fn headings(&self) -> Result<Vec<(String, usize)>> {
        let mut count: BTreeMap<String, usize> = BTreeMap::new();
        for clip in self.clips()? {
            for heading in clip.headings {
                *count.entry(heading).or_default() += 1;
            }
        }
        Ok(count.into_iter().collect())
    }

    /// Clips of sound that have no audio of their own yet and have not been
    /// tried at these ends, each with the episode's file if it is here.
    pub fn clips_to_cut(&self) -> Result<Vec<(Clip, String)>> {
        let tried: HashSet<(String, u64, u64)> = {
            let mut q = self.store.db.prepare_cached("SELECT id, from_at, to_at FROM clip_cut")?;
            let rows = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?.to_bits(), r.get::<_, f64>(2)?.to_bits())))?;
            rows.collect::<std::result::Result<_, _>>()?
        };
        let mut out = Vec::new();
        for clip in self.clips()? {
            if !clip.is_sound() || clip.file.is_some() || tried.contains(&(clip.id.clone(), clip.from.to_bits(), clip.to.to_bits())) {
                continue;
            }
            if let Some(file) = self.download_file(&clip.entry)? {
                out.push((clip, file));
            }
        }
        Ok(out)
    }

    /// Note that a clip's audio has been cut into a file of its own. An
    /// empty file name means it could not be cut, and is not tried again
    /// at these ends.
    pub fn note_clip_cut(&mut self, clip: &Clip, file: &str, bytes: u64) -> Result<()> {
        self.store.db.execute(
            "INSERT OR REPLACE INTO clip_cut (id, file, bytes, from_at, to_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![clip.id, file, bytes as i64, clip.from, clip.to],
        )?;
        Ok(())
    }

    /// Put one entry on a shelf by hand, apart from its feed. Its details
    /// are kept with it, so it survives the feed dropping it and shows on
    /// devices that never fetched it.
    pub fn keep(&mut self, key: &str, shelf_id: &str) -> Result<()> {
        let e = self.entry(key)?;
        let shelf = self.shelf(shelf_id)?;
        let kept = json!({
            "shelf": shelf.id, "feed": e.feed, "feed-title": e.feed_title,
            "title": e.title, "published": e.published, "link": e.link,
            "audio": e.audio, "audio-kind": e.audio_kind, "seconds": e.seconds,
        });
        self.store.set(&format!("entry/{}", e.key), "kept", kept)
    }

    /// Pin an entry to the top of its shelf, or let it go again.
    pub fn pin(&mut self, key: &str, pinned: bool) -> Result<()> {
        let e = self.entry(key)?;
        self.store.set(&format!("entry/{}", e.key), "pinned", Value::Bool(pinned))
    }

    // ---- Up next (SPEC.md §4.1): a line of your own, across shelves ----

    /// The keys in the line, first to play first, as they were recorded.
    fn line_keys(&self) -> Result<Vec<String>> {
        Ok(match self.store.get(LINE, "keys")? {
            Some(Value::Array(keys)) => keys.into_iter().filter_map(|k| k.as_str().map(str::to_string)).collect(),
            _ => Vec::new(),
        })
    }

    fn set_line(&mut self, keys: Vec<String>) -> Result<()> {
        self.store.set(LINE, "keys", json!(keys))
    }

    /// What comes after this among its own feed's entries with sound, in
    /// the shelf's order: only what is on the same shelf, and not what the
    /// shelf has let go (finished, where finished things go).
    pub fn next_of_feed(&self, key: &str) -> Result<Vec<Entry>> {
        let e = self.entry(key)?;
        let all = self.entries(Scope::Feed(&e.feed), true)?;
        let shown: HashSet<String> = self.entries(Scope::Feed(&e.feed), false)?.into_iter().map(|x| x.key).collect();
        let Some(at) = all.iter().position(|x| x.key == e.key) else { return Ok(Vec::new()) };
        Ok(all.into_iter().skip(at + 1).filter(|x| x.audio.is_some() && x.shelf == e.shelf && shown.contains(&x.key)).collect())
    }

    /// What is lined up to play, in order. Something that has since left
    /// its feed, or is not on this device's copy of it, is passed over.
    pub fn up_next(&self) -> Result<Vec<Entry>> {
        Ok(self.line_keys()?.iter().filter_map(|k| self.entry(k).ok()).filter(|e| e.audio.is_some()).collect())
    }

    /// Put something at the front of the line, or with `last` at its end.
    /// It is in the line once, wherever it was before.
    pub fn line_up(&mut self, key: &str, last: bool) -> Result<()> {
        let e = self.entry(key)?;
        if e.audio.is_none() {
            return err("there is nothing to play in that, so it cannot be lined up");
        }
        let mut keys = self.line_keys()?;
        keys.retain(|k| *k != e.key);
        if last {
            keys.push(e.key);
        } else {
            keys.insert(0, e.key);
        }
        self.set_line(keys)
    }

    /// Take something out of the line. Playing it does this.
    pub fn line_remove(&mut self, key: &str) -> Result<()> {
        let mut keys = self.line_keys()?;
        let before = keys.len();
        keys.retain(|k| !k.starts_with(key) || key.is_empty());
        if keys.len() == before {
            return Ok(());
        }
        self.set_line(keys)
    }

    /// Put the line in this order. Anything in it that is not named keeps
    /// its place after those that are; anything named that is not in it
    /// is ignored.
    pub fn line_order(&mut self, order: &[String]) -> Result<()> {
        let keys = self.line_keys()?;
        let mut next: Vec<String> = Vec::new();
        for k in order {
            if keys.contains(k) && !next.contains(k) {
                next.push(k.clone());
            }
        }
        for k in &keys {
            if !next.contains(k) {
                next.push(k.clone());
            }
        }
        if next == keys {
            return Ok(());
        }
        self.set_line(next)
    }

    pub fn line_clear(&mut self) -> Result<()> {
        if self.line_keys()?.is_empty() {
            return Ok(());
        }
        self.set_line(Vec::new())
    }

    /// Put an entry back with its feed.
    pub fn unkeep(&mut self, key: &str) -> Result<()> {
        let e = self.entry(key)?;
        self.store.set(&format!("entry/{}", e.key), "kept", Value::Null)
    }
}

/// This device's settings: name, what it starts as, least, most.
/// `fetch-every` is minutes between looks for anything new (0 is never);
/// `download-space` is the megabytes downloads may take;
/// `mobile-downloads` is whether the shelves' own downloads come over a
/// connection paid for by the amount used.
pub const DEVICE_SETTINGS: [(&str, f64, f64, f64); 5] = [
    ("fetch-every", 1440.0, 0.0, 10080.0),
    ("download-space", 5000.0, 0.0, 4_000_000.0),
    ("ask-apple", 0.0, 0.0, 1.0),
    ("ask-fyyd", 0.0, 0.0, 1.0),
    ("mobile-downloads", 0.0, 0.0, 1.0),
];

fn mark_download(e: &mut Entry, downloads: &HashMap<String, DownloadRow>) {
    if let Some(row) = downloads.get(&e.key) {
        e.downloaded = row.file.is_some();
        e.asked = row.asked.is_some() && row.file.is_none();
        e.stuck = row.failed && row.file.is_none();
    }
}

fn entry_from_kept(key: &str, kept: &Value) -> Entry {
    let text = |name: &str| kept.get(name).and_then(Value::as_str).map(str::to_string);
    Entry {
        key: key.to_string(),
        feed: text("feed").unwrap_or_default(),
        feed_title: text("feed-title").unwrap_or_default(),
        title: text("title").unwrap_or_else(|| "(no title)".into()),
        published: kept.get("published").and_then(Value::as_i64),
        link: text("link"),
        audio: text("audio"),
        audio_kind: text("audio-kind"),
        seconds: kept.get("seconds").and_then(Value::as_i64),
        ..Entry::default()
    }
}

fn millis() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// Headings as given, tidied: no blanks, none twice.
fn tidy_headings(headings: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for h in headings {
        let h = h.split_whitespace().collect::<Vec<_>>().join(" ");
        if !h.is_empty() && !out.iter().any(|x| x.to_lowercase() == h.to_lowercase()) {
            out.push(h);
        }
    }
    out
}
