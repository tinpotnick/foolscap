//! What the app does, short of drawing it. The interface, whether in the
//! app's window or a browser on the development bridge, calls one entry
//! point with a command name and JSON, and gets JSON back.
//!
//! The library is held behind a lock that is let go while anything is
//! fetched, so a slow site never freezes the interface.

use foolscap_core::library::{Finished, Library, Scope, Show};
use base64::Engine;
use foolscap_core::{feed, net, opml, Entry, Shelf};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

mod meet;

pub struct Shell {
    library: Mutex<Library>,
    /// The folder the store is in. Downloads are kept in `downloads` here.
    dir: PathBuf,
    work: Mutex<Work>,
    wake: Condvar,
    /// Where the page finds downloaded audio, once `start` has been called.
    files: OnceLock<String>,
    /// Held for a round of the work behind the scenes, so that two are
    /// never under way at once.
    turn: Mutex<()>,
    /// This shell, for the threads that answer other devices; set once
    /// it may listen for them (`listen`).
    me: OnceLock<std::sync::Weak<Shell>>,
}

/// What the work behind the scenes is doing, for the interface to show.
#[derive(Default)]
struct Work {
    /// Downloads have been looked over this run for what is not sound.
    swept: bool,
    /// Goes up whenever that work changes what a screen would show.
    changed: u64,
    /// The download under way: its entry, bytes so far, bytes expected.
    downloading: Option<(String, u64, Option<u64>)>,
    /// Downloads are waiting, and there is no room left for them.
    no_room: bool,
    /// Whether the connection is paid for by the amount used, where the
    /// device says. `None` where it does not: nothing is held back.
    metered: Option<bool>,
    /// Downloads are waiting for a connection that is not.
    for_wifi: bool,
    /// When a round done for the phone, with the app closed, must be over.
    until: Option<Instant>,
    /// Something was done that the work should look at now.
    nudged: bool,
    /// A download to give up on, because it was removed by hand.
    stop: Option<String>,
    /// When each download was last played from, so it is not removed
    /// from under the player.
    served: HashMap<String, Instant>,
    /// Whether this device is listening for the person's others, and on
    /// which port (SPEC.md §8.3).
    listening: Option<u16>,
    /// When the others were last called, and how it went for the page.
    called: Option<Instant>,
    /// Something was changed here since they were last called.
    unsent: bool,
    /// Kept for a car's screen (`keep_for_car`), and as of which change.
    car: bool,
    car_at: Option<u64>,
    /// Since when a look for new things has reached nothing at all.
    dark: Option<Instant>,
    /// When each feed was last tried, so a failing one is not hammered.
    tried: HashMap<String, Instant>,
}

/// A download played from within this long is not removed yet.
const IN_USE: Duration = Duration::from_secs(600);

/// Commands that only look. The rest may change what should be on the
/// device, so the work behind the scenes is woken after them.
const LOOKS: [&str; 19] =
    ["after", "overview", "entries", "entry", "covers", "export", "backup", "devices", "status", "device", "about", "clips", "line", "lists", "find", "shelf_list", "ask", "art", "peek"];

/// Where the open index of lists is kept (SPEC.md §6.1). It is a list
/// like any other, offered to begin with. `FOOLSCAP_INDEX` names another
/// place, for trying a copy.
const INDEX: &str = "https://tinpotnick.github.io/foolscap-index/index.opml";

fn index_address() -> String {
    std::env::var("FOOLSCAP_INDEX").ok().filter(|a| !a.trim().is_empty()).unwrap_or_else(|| INDEX.to_string())
}

/// A catalogue that can be asked for a name (SPEC.md §6.3): the name it
/// goes by, and where it is asked. `FOOLSCAP_CATALOGUE` (Apple) and
/// `FOOLSCAP_FYYD` name other places, for trying them.
fn catalogue(who: &str) -> Result<(&'static str, String), String> {
    let (_, name, address) =
        foolscap_core::catalogue::WHO.iter().find(|(short, ..)| *short == who).ok_or("that is not a catalogue this app can ask")?;
    let other = std::env::var(if who == "apple" { "FOOLSCAP_CATALOGUE" } else { "FOOLSCAP_FYYD" }).ok().filter(|a| !a.trim().is_empty());
    Ok((name, other.unwrap_or_else(|| address.to_string())))
}

include!(concat!(env!("OUT_DIR"), "/carried.rs"));

/// What is said of a list shown from the copy that came with the app.
const CARRIED_COPY: &str = "carried";

/// The copy of one of the open index's own lists that came with the app,
/// for when the index cannot be reached and nothing of it is kept yet.
fn carried(address: &str) -> Option<&'static str> {
    let index = index_address();
    let base = &index[..index.rfind('/')? + 1];
    let path = address.strip_prefix(base)?;
    CARRIED.iter().find(|(name, _)| *name == path).map(|(_, text)| *text)
}

/// How a failure to reach a site at all begins, as `net` words it.
const UNREACHED: &str = "could not reach the site";
/// A feed whose last fetch failed is tried again after this long.
const FAILED_RETRY: Duration = Duration::from_secs(900);
/// With nothing reached, the look for new things is tried again this soon.
const DARK_RETRY: Duration = Duration::from_secs(300);
/// Nothing reached for this long, and the failures are noted against the feeds.
const DARK_FOR: Duration = Duration::from_secs(900);

/// A list kept here is looked at again when opened if it is older than this.
const LIST_STALE: i64 = 6 * 3600;
/// Followed lists are looked at again behind the scenes this often.
const LIST_EVERY: i64 = 24 * 3600;

type Reply = Result<Value, String>;

fn list_line(l: &foolscap_core::lists::List) -> Value {
    json!({
        "id": l.id, "address": l.address, "title": l.title, "keeper": l.keeper,
        "fetched": l.fetched, "problem": l.problem, "followed": l.followed,
        "count": l.count, "new": l.new, "more": l.more,
    })
}

/// One thing a list names. `followed` is the shelf a feed is on, if it is
/// followed already.
fn named_line(n: &foolscap_core::lists::Named, followed: &HashMap<String, String>) -> Value {
    json!({
        "title": n.title, "address": n.address, "site": n.site, "about": n.about,
        "feed": Library::feed_id(&n.address), "picture": n.picture,
        "list": n.is_list, "under": n.under, "new": n.new, "gone": n.gone,
        "followed": if n.is_list { None } else { followed.get(&Library::feed_id(&n.address)) },
    })
}

fn found_line(f: &foolscap_core::lists::Found, followed: &HashMap<String, String>) -> Value {
    let mut line = named_line(&f.named, followed);
    line["from"] = json!({ "id": f.list, "title": f.list_title });
    line
}

/// Whether an entry has every one of these words, in its title, its
/// feed's name or what it says of itself. Marks of HTML are not words.
fn found_in(e: &Entry, words: &[String]) -> bool {
    let mut hay = format!("{} {} ", e.title, e.feed_title).to_lowercase();
    let mut inside = false;
    for c in e.summary.as_deref().unwrap_or("").chars() {
        match c {
            '<' => inside = true,
            '>' => {
                inside = false;
                hay.push(' ');
            }
            c if !inside => hay.extend(c.to_lowercase()),
            _ => {}
        }
    }
    words.iter().all(|w| hay.contains(w.as_str()))
}

fn text<'a>(args: &'a Value, name: &str) -> Result<&'a str, String> {
    args[name].as_str().ok_or_else(|| format!("the interface did not say which {name}"))
}

fn number(args: &Value, name: &str) -> Result<f64, String> {
    args[name].as_f64().ok_or_else(|| format!("the interface did not say {name}"))
}

/// A list of names from the interface; anything else is no names.
fn names(value: &Value) -> Vec<String> {
    value.as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default()
}

fn plain<T>(result: foolscap_core::Result<T>) -> Result<T, String> {
    result.map_err(|e| e.0)
}

impl Shell {
    /// Open the store kept in a folder, making both if need be.
    pub fn open(dir: &Path) -> Result<Shell, String> {
        std::fs::create_dir_all(dir).map_err(|e| format!("could not make {}: {e}", dir.display()))?;
        let downloads = dir.join("downloads");
        std::fs::create_dir_all(&downloads).map_err(|e| format!("could not make {}: {e}", downloads.display()))?;
        Ok(Shell {
            library: Mutex::new(plain(Library::open(&dir.join("foolscap.db")))?),
            dir: dir.to_path_buf(),
            work: Mutex::new(Work::default()),
            wake: Condvar::new(),
            files: OnceLock::new(),
            turn: Mutex::new(()),
            me: OnceLock::new(),
        })
    }

    /// Begin the work behind the scenes: looking for new things now and
    /// then, downloading what the shelves ask for, removing what they say
    /// should go, and handing downloaded audio to the player. Without this
    /// the shell only answers what it is asked.
    pub fn start(self: &Arc<Shell>) {
        if self.files.get().is_some() {
            return;
        }
        match serve_files(self.clone()) {
            Ok(base) => {
                let _ = self.files.set(base);
            }
            Err(e) => eprintln!("downloads cannot be played: {e}"),
        }
        let shell = self.clone();
        std::thread::spawn(move || {
            let tick = std::env::var("FOOLSCAP_TICK_MS").ok().and_then(|t| t.parse().ok()).unwrap_or(30_000);
            loop {
                {
                    let _turn = shell.turn.lock().unwrap_or_else(|e| e.into_inner());
                    shell.meet_due();
                    shell.fetch_due();
                    shell.fetch_lists();
                    shell.fetch_wholes();
                    shell.run_downloads();
                    shell.cut_clips();
                    shell.write_for_car();
                }
                let mut work = shell.work();
                if !work.nudged {
                    work = shell.wake.wait_timeout(work, Duration::from_millis(tick)).unwrap_or_else(|e| e.into_inner()).0;
                }
                work.nudged = false;
            }
        });
    }

    /// One round of the work behind the scenes, and no more: for a phone
    /// that wakes the app now and then while it is closed (SPEC.md §9.4).
    /// A download not finished in the time given is left for next time.
    pub fn round(&self, at_most: Duration) {
        let _turn = self.turn.lock().unwrap_or_else(|e| e.into_inner());
        self.work().until = Some(Instant::now() + at_most);
        self.meet_due();
        self.fetch_due();
        self.fetch_wholes();
        self.run_downloads();
        self.work().until = None;
        self.write_for_car();
    }

    /// From now on, keep beside the store what a car's screen is to show
    /// (SPEC.md §9.2b): `car.json`, and each feed's cover in `car/`. The
    /// phone's player reads them, being a process of its own that may be
    /// asked by a car when the app is not open.
    pub fn keep_for_car(&self) {
        self.work().car = true;
        self.write_for_car();
    }

    fn write_for_car(&self) {
        // As of what was fetched and of every change made by hand: where
        // something was stopped is one of those, and a car must begin there.
        let made: u64 = self.library().store().levels().map(|l| l.values().sum()).unwrap_or(0);
        {
            let mut work = self.work();
            let stamp = work.changed + made;
            if !work.car || work.car_at == Some(stamp) {
                return;
            }
            work.car_at = Some(stamp);
        }
        let Ok(list) = self.for_car() else { return };
        let draft = self.dir.join("car.json.part");
        if std::fs::write(&draft, list.to_string()).is_ok() {
            let _ = std::fs::rename(&draft, self.dir.join("car.json"));
        }
    }

    /// What can be played, laid out for choosing at a glance: what is
    /// next, each shelf by feed, and what is on this device. Only what
    /// has audio; each with all the player needs to begin it.
    pub fn for_car(&self) -> Reply {
        const EACH: usize = 25;
        let library = self.library();
        let shelves = plain(library.shelves())?;
        let covers = self.dir.join("car");
        let _ = std::fs::create_dir_all(&covers);
        let item = |e: &Entry| -> Option<Value> {
            let address = e.audio.clone()?;
            let shelf = shelves.iter().find(|s| s.id == e.shelf)?;
            let file = if e.downloaded { self.path_of(library.download_file(&e.key).ok()?.as_deref()) } else { None };
            Some(json!({
                "key": e.key, "title": e.title, "feed": e.feed, "feedTitle": e.feed_title,
                "url": file.unwrap_or(address),
                "position": (library.start_position(&e.key).unwrap_or(0.0) * 1000.0) as i64,
                "speed": shelf.speed, "back": shelf.skip_back * 1000, "forward": shelf.skip_forward * 1000,
            }))
        };
        let mut next: Vec<Value> = plain(library.up_next())?.iter().filter_map(&item).collect();
        let mut held = Vec::new();
        let mut out = Vec::new();
        for shelf in &shelves {
            let entries = plain(library.entries(Scope::Shelf(&shelf.id), true))?;
            let waits = |e: &&Entry| !e.done && (!e.before || shelf.finished == Finished::Stays || e.pinned);
            let mut feeds: Vec<(String, String, Vec<&Entry>)> = Vec::new();
            for e in entries.iter().filter(|e| e.audio.is_some()) {
                if e.downloaded {
                    held.extend(item(e));
                }
                match feeds.iter_mut().find(|(id, ..)| *id == e.feed) {
                    Some((.., list)) => list.push(e),
                    None => feeds.push((e.feed.clone(), e.feed_title.clone(), vec![e])),
                }
            }
            let mut shown = Vec::new();
            for (id, title, list) in feeds {
                // What waits, in the shelf's order; all of it where nothing does.
                let waiting: Vec<&Entry> = list.iter().copied().filter(waits).collect();
                let part = waiting.iter().find(|e| e.position > 0.0).copied();
                let from = if waiting.is_empty() { list } else { waiting };
                // Part heard, a feed's one comes first among what is next.
                if let Some(first) = part.or(from.first().copied()).filter(|e| !e.done) {
                    if !next.iter().any(|n| n["key"] == first.key) {
                        match (part.is_some(), item(first)) {
                            (true, Some(it)) => next.insert(0, it),
                            (false, Some(it)) => next.push(it),
                            _ => {}
                        }
                    }
                }
                let cover = covers.join(format!("{id}.png"));
                if !cover.exists() {
                    if let Ok(Some(picture)) = library.cover(&id) {
                        let _ = std::fs::write(&cover, picture);
                    }
                }
                shown.push(json!({
                    "id": id, "title": title,
                    "cover": cover.exists().then(|| cover.display().to_string()),
                    "entries": from.iter().take(EACH).filter_map(|e| item(e)).collect::<Vec<_>>(),
                }));
            }
            out.push(json!({ "id": shelf.id, "name": shelf.name, "feeds": shown }));
        }
        next.truncate(30);
        held.truncate(60);
        Ok(json!({ "next": next, "held": held, "shelves": out }))
    }

    /// Told by the device: whether its connection is paid for by the
    /// amount used.
    pub fn connection(&self, metered: bool) {
        let mut work = self.work();
        if work.metered != Some(metered) {
            work.metered = Some(metered);
            work.changed += 1;
            work.nudged = true;
            self.wake.notify_all();
        }
    }

    fn work(&self) -> MutexGuard<'_, Work> {
        self.work.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn changed(&self) {
        self.work().changed += 1;
    }

    fn downloads(&self) -> PathBuf {
        self.dir.join("downloads")
    }

    /// Where one of the downloaded files is, if it is there.
    fn path_of(&self, name: Option<&str>) -> Option<String> {
        let path = self.downloads().join(name?);
        path.is_file().then(|| path.display().to_string())
    }

    fn library(&self) -> MutexGuard<'_, Library> {
        // A panic elsewhere leaves the data as the last transaction left it.
        self.library.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn call(&self, command: &str, args: &Value) -> Reply {
        let reply = self.answer(command, args);
        if reply.is_ok() && !LOOKS.contains(&command) {
            let mut work = self.work();
            // Something may have changed that the person's other devices lack.
            work.unsent = true;
            work.nudged = true;
            drop(work);
            self.wake.notify_all();
        }
        reply
    }

    fn answer(&self, command: &str, args: &Value) -> Reply {
        match command {
            "overview" => self.overview(),
            "entries" => self.entries(args),
            "entry" => self.entry(text(args, "key")?),
            "follow" => self.follow(text(args, "address")?, text(args, "shelf")?),
            "refresh" => self.refresh(text(args, "feed")?),
            "unfollow" => self.change(|l| l.unsubscribe(text(args, "feed")?).map_err(|e| e.0)),
            "move" => self.change(|l| plain(l.move_feed(text(args, "feed")?, text(args, "shelf")?))),
            "done" => self.change(|l| plain(l.finish(text(args, "key")?))),
            "new" => self.change(|l| plain(l.mark_new(text(args, "key")?))),
            "position" => {
                let seconds = args["seconds"].as_f64().ok_or("the interface did not say where")?;
                self.change(|l| plain(l.set_position(text(args, "key")?, seconds)))
            }
            "keep" => self.change(|l| plain(l.keep(text(args, "key")?, text(args, "shelf")?))),
            "unkeep" => self.change(|l| plain(l.unkeep(text(args, "key")?))),
            "whole" => self.whole(text(args, "key")?),
            "whole_remove" => self.change(|l| plain(l.drop_whole(text(args, "key")?))),
            "feed_whole" => {
                let whole = args["value"].as_bool().ok_or("the interface did not say yes or no")?;
                self.change(|l| plain(l.set_feed_whole(text(args, "feed")?, whole)))
            }
            "clips" => {
                let library = self.library();
                let clips: Vec<Value> = plain(library.clips())?.iter().map(|c| self.clip_line(&library, c)).collect();
                let headings: Vec<Value> =
                    plain(library.headings())?.into_iter().map(|(name, count)| json!({ "name": name, "count": count })).collect();
                Ok(json!({ "clips": clips, "headings": headings }))
            }
            "clip_keep" => {
                let key = text(args, "key")?;
                let note = args["note"].as_str().unwrap_or("");
                let headings = names(&args["headings"]);
                let mut library = self.library();
                let id = match args["passage"].as_str() {
                    Some(passage) => plain(library.clip_passage(key, passage, note, &headings))?,
                    None => {
                        let (from, to) = (number(args, "from")?, number(args, "to")?);
                        plain(library.clip_sound(key, from, to, note, &headings))?
                    }
                };
                Ok(json!({ "id": id }))
            }
            "clip_note" => self.change(|l| plain(l.set_clip_note(text(args, "id")?, text(args, "note")?))),
            "clip_headings" => self.change(|l| plain(l.set_clip_headings(text(args, "id")?, &names(&args["headings"])))),
            "clip_trim" => self.change(|l| plain(l.trim_clip(text(args, "id")?, number(args, "from")?, number(args, "to")?))),
            "clip_remove" => {
                let file = plain(self.library().remove_clip(text(args, "id")?))?;
                if let Some(file) = file {
                    let _ = std::fs::remove_file(self.downloads().join(file));
                }
                Ok(Value::Null)
            }
            // Up next: the line of what is to play, in your own order.
            "line" => {
                let waiting = plain(self.library().up_next())?;
                let left: f64 = waiting.iter().map(|e| (e.seconds.unwrap_or(0) as f64 - e.position).max(0.0)).sum();
                Ok(json!({ "entries": waiting.iter().map(line).collect::<Vec<_>>(), "seconds": left }))
            }
            // What the shelf's rule plays when this one ends, where the rule
            // is the next of its feed: a few, in order.
            "after" => {
                let next = plain(self.library().next_of_feed(text(args, "key")?))?;
                Ok(json!({ "keys": next.iter().take(5).map(|e| e.key.clone()).collect::<Vec<_>>() }))
            }
            "line_next" => self.change(|l| l.line_up(text(args, "key")?, false).map_err(|e| e.0)),
            "line_last" => self.change(|l| l.line_up(text(args, "key")?, true).map_err(|e| e.0)),
            "line_remove" => self.change(|l| plain(l.line_remove(text(args, "key")?))),
            "line_order" => self.change(|l| plain(l.line_order(&names(&args["keys"])))),
            "line_clear" => self.change(|l| plain(l.line_clear())),
            "pin" => self.change(|l| plain(l.pin(text(args, "key")?, true))),
            "unpin" => self.change(|l| plain(l.pin(text(args, "key")?, false))),
            "shelf_add" => {
                let shelf = plain(self.library().add_shelf(text(args, "name")?))?;
                Ok(json!({ "id": shelf.id }))
            }
            "shelf_set" => self.change(|l| {
                plain(l.set_shelf(text(args, "shelf")?, text(args, "setting")?, text(args, "value")?))
            }),
            "shelf_remove" => self.change(|l| plain(l.remove_shelf(text(args, "shelf")?))),
            "import" => {
                let added = plain(opml::import(&mut self.library(), text(args, "text")?, text(args, "shelf")?))?;
                Ok(json!({ "added": added }))
            }
            "covers" => self.covers(args),
            "download" => self.change(|l| plain(l.ask_download(text(args, "key")?))),
            "download_remove" => self.download_remove(text(args, "key")?),
            "status" => self.status(),
            "device" => self.device(),
            "about" => Ok(json!({ "version": env!("CARGO_PKG_VERSION") })),
            "connection" => {
                self.connection(args["metered"].as_bool().ok_or("say whether the connection is metered")?);
                Ok(Value::Null)
            }
            "device_set" => {
                self.change(|l| plain(l.set_device_setting(text(args, "setting")?, text(args, "value")?)))
            }
            "export" => Ok(json!({ "text": plain(opml::export(&self.library()))? })),
            "devices" => self.devices(),
            "pair_show" => self.pair_show(),
            "pair_join" => self.pair_join(text(args, "link")?),
            "meet_now" => self.meet_now(args["device"].as_str()),
            "peer_remove" => self.peer_remove(text(args, "device")?),
            "pair_leave" => self.pair_leave(),
            "backup" => Ok(json!({ "text": plain(foolscap_core::backup::write(&self.library()))? })),
            // A file brought in: a backup, or else feeds from another app.
            "bring_in" => {
                let words = text(args, "text")?;
                if foolscap_core::backup::is_backup(words) {
                    let taken = plain(foolscap_core::backup::read(&mut self.library(), words))?;
                    self.changed();
                    Ok(json!({ "backup": true, "changes": taken.changes, "held": taken.held, "added": taken.feeds }))
                } else {
                    let added = plain(opml::import(&mut self.library(), words, text(args, "shelf")?))?;
                    Ok(json!({ "backup": false, "added": added }))
                }
            }
            "shelf_list" => {
                let (text, count) = plain(opml::shelf_list(
                    &self.library(),
                    text(args, "shelf")?,
                    args["title"].as_str().unwrap_or(""),
                    args["keeper"].as_str().unwrap_or(""),
                ))?;
                Ok(json!({ "text": text, "count": count }))
            }
            "lists" => self.lists(),
            "list_open" => self.list_open(text(args, "address")?, args["again"].as_bool().unwrap_or(false)),
            "list_follow" => {
                plain(self.library().follow_list(text(args, "address")?))?;
                self.list_open(text(args, "address")?, false)
            }
            "list_unfollow" => self.change(|l| plain(l.unfollow_list(text(args, "id")?))),
            "list_looked" => self.change(|l| plain(l.list_looked(text(args, "id")?, foolscap_core::now()))),
            "find" => self.find(text(args, "words")?),
            "ask" => self.ask(args["who"].as_str().unwrap_or("apple"), text(args, "words")?),
            "peek" => self.peek(text(args, "address")?),
            "art" => self.art(text(args, "address")?, args["picture"].as_str(), args["site"].as_str()),
            other => Err(format!("the app does not know how to \"{other}\"")),
        }
    }

    /// A clip as the interface is told of it. Its sound plays from its own
    /// file once it has one, and from the episode until then.
    fn clip_line(&self, library: &Library, c: &foolscap_core::library::Clip) -> Value {
        let source = library.entry(&c.entry).ok();
        let base = self.files.get();
        let own = c.file.is_some();
        let address = if !c.is_sound() {
            None
        } else if let (true, Some(base)) = (own, base) {
            Some(format!("{base}{}/clip", c.id))
        } else {
            source.as_ref().and_then(|e| match (e.downloaded, base) {
                (true, Some(base)) => Some(format!("{base}{}", e.key)),
                _ => e.audio.clone(),
            })
        };
        json!({
            "id": c.id, "entry": c.entry, "feed": c.feed, "title": c.title, "feedTitle": c.feed_title,
            "link": c.link, "from": c.from, "to": c.to, "passage": c.passage, "note": c.note,
            "headings": c.headings, "made": c.made, "sound": c.is_sound(),
            "own": own, "audioAddress": address, "entryHere": source.is_some(),
            "audioFile": if !c.is_sound() { None } else if own { self.path_of(c.file.as_deref()) } else {
                source.as_ref().filter(|e| e.downloaded).and_then(|e| self.path_of(library.download_file(&e.key).ok().flatten().as_deref()))
            },
        })
    }

    /// Cut the audio for clips that have none of their own yet, from
    /// episodes that are on this device (SPEC.md §5).
    fn cut_clips(&self) {
        let Ok(waiting) = self.library().clips_to_cut() else { return };
        for (clip, episode) in waiting {
            let cut = episode
                .ends_with(".mp3")
                .then(|| std::fs::read(self.downloads().join(&episode)).ok())
                .flatten()
                .and_then(|bytes| foolscap_core::cut::mp3(&bytes, clip.from, clip.to));
            let name = format!("clip-{}.mp3", clip.id);
            let _ = match cut {
                Some(bytes) if std::fs::write(self.downloads().join(&name), &bytes).is_ok() => {
                    self.library().note_clip_cut(&clip, &name, bytes.len() as u64)
                }
                // Not a kind that can be cut this way: it goes on playing
                // from the episode, which is kept for it.
                _ => self.library().note_clip_cut(&clip, "", 0),
            };
            self.changed();
        }
    }

    // ---- Lists (SPEC.md §6.1) -------------------------------------------

    /// The lists that are followed, what they have added, and where the
    /// open index is.
    fn lists(&self) -> Reply {
        let library = self.library();
        let followed = self.followed_feeds(&library)?;
        let lists = plain(library.followed_lists())?;
        let index = index_address();
        let index_id = Library::list_id(&index);
        Ok(json!({
            "lists": lists.iter().map(list_line).collect::<Vec<_>>(),
            "added": plain(library.lists_added())?.iter().map(|f| found_line(f, &followed)).collect::<Vec<_>>(),
            "index": { "address": index, "id": index_id, "followed": lists.iter().any(|l| l.id == index_id) },
        }))
    }

    /// The feeds that are followed, as id to the name of the shelf each is on.
    fn followed_feeds(&self, library: &Library) -> Result<HashMap<String, String>, String> {
        let shelves: HashMap<String, String> = plain(library.shelves())?.into_iter().map(|s| (s.id, s.name)).collect();
        Ok(plain(library.feeds())?.into_iter().map(|f| (f.id, shelves.get(&f.shelf).cloned().unwrap_or_default())).collect())
    }

    /// Fetch a list and keep what it names. The library is let go while
    /// the site is asked.
    fn fetch_list(&self, address: &str) -> Result<(), String> {
        match net::list(address) {
            Ok(file) => {
                let mut library = self.library();
                let now = foolscap_core::now();
                plain(library.store_list(address, &file, now))?;
                plain(library.note_list_reached(address, now))
            }
            Err(e) => {
                let _ = self.library().note_list_problem(address, &e.0);
                Err(e.0)
            }
        }
    }

    /// A list and what it names. It is fetched if it is not kept here, if
    /// what is kept is old, or if asked to look again. A list that cannot
    /// be reached is shown as it was last kept, and says so.
    fn list_open(&self, address: &str, again: bool) -> Reply {
        let address = address.trim();
        if !(address.starts_with("http://") || address.starts_with("https://")) {
            return Err("a list is opened by its address, which starts with http".into());
        }
        let id = Library::list_id(address);
        let kept = plain(self.library().list(&id))?.and_then(|l| l.fetched);
        let due = again || kept.is_none_or(|at| foolscap_core::now() - at > LIST_STALE);
        let tried = if due { self.fetch_list(address) } else { Ok(()) };
        // The open index comes with the app, so it can be read before it
        // has ever been reached. Until it is reached, what is shown is
        // the copy that came with this app, not one kept from an older
        // app: a newer app brings newer lists.
        if !plain(self.library().list_reached(&id))? {
            match carried(address).and_then(|text| opml::read_list(text, address).ok()) {
                Some(file) => {
                    // Not due, it keeps the time it had, so it is asked for again when it would have been.
                    let at = if due { foolscap_core::now() } else { kept.unwrap_or_else(foolscap_core::now) };
                    let mut library = self.library();
                    plain(library.store_list(address, &file, at))?;
                    plain(library.note_list_problem(address, CARRIED_COPY))?;
                }
                None => {
                    if kept.is_none() {
                        tried?;
                    }
                }
            }
        }
        let library = self.library();
        let followed = self.followed_feeds(&library)?;
        let list = plain(library.list(&id))?.ok_or("that list is not kept here")?;
        let names: Vec<Value> = plain(library.list_names(&id))?.iter().map(|n| named_line(n, &followed)).collect();
        let mut line = list_line(&list);
        line["names"] = Value::Array(names);
        Ok(line)
    }

    /// Look for something by name: in what is followed, and in the lists
    /// kept on this device. Nobody is asked.
    fn find(&self, words: &str) -> Reply {
        let library = self.library();
        let followed = self.followed_feeds(&library)?;
        let wanted: Vec<String> = words.split_whitespace().map(str::to_lowercase).collect();
        let yours: Vec<Value> = plain(library.feeds())?
            .iter()
            .filter(|f| !wanted.is_empty() && wanted.iter().all(|w| f.title.to_lowercase().contains(w)))
            .map(|f| json!({ "feed": f.id, "title": f.title, "followed": followed.get(&f.id) }))
            .collect();
        let found = plain(library.find_in_lists(words))?;
        Ok(json!({
            "asks": {
                "apple": plain(library.device_setting("ask-apple"))? > 0.0,
                "fyyd": plain(library.device_setting("ask-fyyd"))? > 0.0,
            },
            "yours": yours,
            "lists": found.iter().filter(|f| !followed.contains_key(&Library::feed_id(&f.named.address))).map(|f| found_line(f, &followed)).collect::<Vec<_>>(),
        }))
    }

    /// Ask a catalogue for a name. This is the one thing here that tells
    /// somebody what was typed, so it is done only when asked for.
    fn ask(&self, who: &str, words: &str) -> Reply {
        let (name, address) = catalogue(who)?;
        let words = words.trim();
        if words.is_empty() {
            return Err("type a name to look for".into());
        }
        let found = plain(net::ask(who, &address, words))?;
        let library = self.library();
        let followed = self.followed_feeds(&library)?;
        let results: Vec<Value> = found
            .iter()
            .map(|a| {
                let feed = Library::feed_id(&a.address);
                let about = [a.by.as_deref(), a.subject.as_deref()].iter().flatten().copied().collect::<Vec<_>>().join(" · ");
                json!({
                    "title": a.title, "address": a.address, "picture": a.picture,
                    "about": about,
                    "followed": followed.get(&feed), "feed": feed,
                })
            })
            .collect();
        Ok(json!({ "by": name, "results": results }))
    }

    /// A look at a feed that is not followed: what it says of itself and
    /// the latest things in it. It is fetched, as following would, and
    /// nothing is kept.
    fn peek(&self, address: &str) -> Reply {
        let (address, parsed, _) = plain(net::find(address))?;
        let feed = Library::feed_id(&address);
        let followed = self.followed_feeds(&self.library())?.get(&feed).cloned();
        let mut entries: Vec<&feed::ParsedEntry> = parsed.entries.iter().collect();
        entries.sort_by_key(|e| std::cmp::Reverse(e.published));
        let latest: Vec<Value> = entries
            .iter()
            .take(8)
            .map(|e| json!({ "title": e.title, "published": e.published, "seconds": e.audio.as_ref().and_then(|a| a.seconds), "audio": e.audio.is_some() }))
            .collect();
        Ok(json!({
            "address": address, "feed": feed, "followed": followed,
            "title": parsed.title, "author": parsed.author, "site": parsed.site, "picture": parsed.image,
            "about": parsed.description.as_deref().map(about),
            "count": parsed.entries.len(), "sound": parsed.entries.iter().any(|e| e.audio.is_some()),
            "latest": latest,
        }))
    }

    /// The picture of something a list or a catalogue named: the one it
    /// was given, else the icon of its site. Fetched once and kept, and
    /// handed over as a picture the page can show without asking anyone.
    fn art(&self, address: &str, picture: Option<&str>, site: Option<&str>) -> Reply {
        let id = Library::feed_id(address);
        let data = |bytes: &[u8]| json!(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)));
        if let Some(kept) = plain(self.library().art(&id, foolscap_core::now()))? {
            return Ok(kept.as_deref().map(data).unwrap_or(Value::Null));
        }
        let web = |a: &&str| a.starts_with("http://") || a.starts_with("https://");
        let found = net::cover(picture.filter(web), site.filter(web), address);
        let bytes = found.as_ref().map(|(p, _)| p.as_slice());
        plain(self.library().store_art(&id, bytes, foolscap_core::now()))?;
        Ok(bytes.map(data).unwrap_or(Value::Null))
    }

    /// Look again at followed lists not looked at for a day.
    fn fetch_lists(&self) {
        let Ok(due) = self.library().lists_due(foolscap_core::now() - LIST_EVERY) else { return };
        let now = Instant::now();
        for address in due {
            // One that failed is left alone for a while.
            let recent = self.work().tried.get(&address).is_some_and(|at| now.duration_since(*at) < Duration::from_secs(1800));
            if recent {
                continue;
            }
            self.work().tried.insert(address.clone(), now);
            if self.fetch_list(&address).is_ok() {
                self.changed();
            }
        }
    }

    fn change(&self, work: impl FnOnce(&mut Library) -> Result<(), String>) -> Reply {
        work(&mut self.library())?;
        Ok(Value::Null)
    }

    /// The shelves, what each holds, and how many things on it are new.
    fn overview(&self) -> Reply {
        let library = self.library();
        let feeds = plain(library.feeds())?;
        let mut shelves = Vec::new();
        for shelf in plain(library.shelves())? {
            let entries = plain(library.entries(Scope::Shelf(&shelf.id), true))?;
            let waiting = |feed: Option<&str>| {
                entries.iter().filter(|e| !e.done && !e.before && feed.is_none_or(|f| e.feed == f && !e.kept)).count()
            };
            let on_shelf: Vec<Value> = feeds
                .iter()
                .filter(|f| f.shelf == shelf.id)
                .map(|f| {
                    json!({
                        "id": f.id, "title": f.title, "address": f.address, "site": f.site,
                        "about": f.description.as_deref().map(about), "author": f.author,
                        "cover": f.cover, "whole": f.whole,
                        "problem": f.problem, "fetched": f.fetched,
                        "waiting": waiting(Some(&f.id)),
                    })
                })
                .collect();
            // What would come next on this shelf, in its own order.
            let next = entries.iter().find(|e| !e.done && !e.before).map(|e| json!({ "key": e.key, "title": e.title, "seconds": e.seconds }));
            shelves.push(json!({
                "id": shelf.id, "name": shelf.name, "settings": settings(&shelf), "next": next,
                "waiting": waiting(None), "total": entries.len(), "feeds": on_shelf,
            }));
        }
        Ok(json!({ "shelves": shelves }))
    }

    /// What is on a shelf or in a feed, by the shelf's rules.
    fn entries(&self, args: &Value) -> Reply {
        let library = self.library();
        let everything = args["everything"].as_bool().unwrap_or(false);
        let (heading, shelf, entries) = match (args["feed"].as_str(), args["shelf"].as_str()) {
            (Some(feed), _) => {
                let feed = plain(library.feed(feed))?;
                let shelf = plain(library.shelf(&feed.shelf))?;
                (feed.title.clone(), shelf, plain(library.entries(Scope::Feed(&feed.id), everything))?)
            }
            (None, Some(shelf)) => {
                let shelf = plain(library.shelf(shelf))?;
                (shelf.name.clone(), shelf.clone(), plain(library.entries(Scope::Shelf(&shelf.id), everything))?)
            }
            _ => return Err("the interface did not say which shelf or feed".into()),
        };
        let limit = args["limit"].as_u64().unwrap_or(200) as usize;
        // Looked for by name (SPEC.md §4.2): everything held is looked
        // through, finished and older too, since asking for a thing by
        // name is asking for it wherever it is.
        let words: Vec<String> = args["find"].as_str().unwrap_or("").to_lowercase().split_whitespace().map(str::to_string).collect();
        let entries = if words.is_empty() {
            entries
        } else {
            let scope = match args["feed"].as_str() {
                Some(feed) => Scope::Feed(feed),
                None => Scope::Shelf(&shelf.id),
            };
            plain(library.entries(scope, true))?.into_iter().filter(|e| found_in(e, &words)).collect()
        };
        // A shelf shown by feed: each feed, with what is next (SPEC.md §4).
        let groups = match (args["feed"].as_str(), shelf.show) {
            _ if !words.is_empty() => None,
            (None, Show::ByFeed) => Some(by_feed(&plain(library.entries(Scope::Shelf(&shelf.id), true))?, &shelf)),
            _ => None,
        };
        Ok(json!({
            "groups": groups,
            "heading": heading,
            "shelf": { "id": shelf.id, "name": shelf.name, "settings": settings(&shelf) },
            "total": entries.len(),
            "entries": entries.iter().take(limit).map(line).collect::<Vec<_>>(),
        }))
    }

    /// One entry in full, with its words made safe to show and what its
    /// shelf says about playing it.
    fn entry(&self, key: &str) -> Reply {
        let library = self.library();
        let e = plain(library.entry(key))?;
        let shelf = plain(library.shelf(&e.shelf))?;
        let body = e.whole.as_deref().or(e.content.as_deref()).or(e.summary.as_deref()).unwrap_or("");
        let mut out = line(&e);
        out["feedWhole"] = json!(library.feed(&e.feed).is_ok_and(|f| f.whole));
        out["link"] = json!(e.link);
        // Downloaded audio is played from this device.
        let local = match (e.downloaded, self.files.get()) {
            (true, Some(base)) => Some(format!("{base}{}", e.key)),
            _ => None,
        };
        out["audioAddress"] = json!(local.or(e.audio.clone()));
        // The same file by its place on this device, for the phone's player,
        // which reads it itself and so plays on when the app has gone.
        if e.downloaded {
            out["audioFile"] = json!(self.path_of(plain(library.download_file(&e.key))?.as_deref()));
        }
        // An article's pictures held here, by the address each came from,
        // so the page can show them without asking their sites.
        let mut held = serde_json::Map::new();
        if let (true, None, Some(base)) = (e.downloaded, &e.audio, self.files.get()) {
            for (n, (address, _)) in plain(library.pictures(&e.key))?.into_iter().enumerate() {
                held.insert(address, json!(format!("{base}{}/{n}", e.key)));
            }
        }
        out["picturesHeld"] = Value::Object(held);
        // What has been kept from this, oldest place first.
        let mut kept: Vec<_> = plain(library.clips())?.into_iter().filter(|c| c.entry == e.key).collect();
        kept.sort_by(|a, b| a.from.total_cmp(&b.from).then(a.made.cmp(&b.made)));
        out["clips"] = kept.iter().map(|c| self.clip_line(&library, c)).collect();
        out["html"] = json!(safe_html(body, e.link.as_deref()));
        out["start"] = json!(plain(library.start_position(&e.key))?);
        out["shelfName"] = json!(shelf.name);
        out["settings"] = settings(&shelf);
        out["goesWhenFinished"] = json!(shelf.finished != Finished::Stays);
        Ok(out)
    }

    /// Follow the feed at or behind an address. The fetching is done with
    /// the library let go.
    fn follow(&self, address: &str, shelf: &str) -> Reply {
        let shelf = plain(self.library().shelf(shelf))?;
        let (address, parsed, page) = plain(net::find(address))?;
        let mut library = self.library();
        let id = plain(library.subscribe(&address, &shelf.id))?;
        let new = plain(library.store_fetched(&id, &parsed, page.etag.as_deref(), page.modified.as_deref()))?;
        let feed = plain(library.feed(&id))?;
        drop(library);
        self.fetch_cover(&id);
        Ok(json!({ "feed": id, "title": feed.title, "shelf": feed.shelf, "new": new }))
    }

    fn refresh(&self, feed: &str) -> Reply {
        let (id, (address, etag, modified)) = {
            let library = self.library();
            let feed = plain(library.feed(feed))?;
            let details = plain(library.fetch_details(&feed.id))?;
            (feed.id, details)
        };
        let outcome = net::fetch(&address, etag.as_deref(), modified.as_deref());
        let new = plain(net::keep(&mut self.library(), &id, outcome))?;
        self.fetch_cover(&id);
        Ok(json!({ "new": new }))
    }

    // ---- Behind the scenes ---------------------------------------------

    /// Look again at every feed not looked at within the time this device
    /// is set to wait.
    fn fetch_due(&self) {
        let (every, feeds) = {
            let library = self.library();
            let Ok(minutes) = library.device_setting("fetch-every") else { return };
            (Duration::from_secs_f64(minutes * 60.0), library.feeds().unwrap_or_default())
        };
        if every.is_zero() {
            return;
        }
        let now = foolscap_core::now();
        let mut any = false;
        let mut reached = false;
        let mut unreached = Vec::new();
        for feed in feeds {
            // One that failed last time is not left for the full wait: it
            // is tried again soon, and as soon as the app is next opened.
            let failed = feed.problem.is_some();
            let wait = if failed { every.min(FAILED_RETRY) } else { every };
            let stale = failed || feed.fetched.is_none_or(|at| (now - at) as f64 >= every.as_secs_f64());
            let lately = self.work().tried.get(&feed.id).is_some_and(|at| at.elapsed() < wait);
            if !stale || lately {
                continue;
            }
            self.work().tried.insert(feed.id.clone(), Instant::now());
            any = true;
            let Ok((address, etag, modified)) = self.library().fetch_details(&feed.id) else { continue };
            let outcome = net::fetch(&address, etag.as_deref(), modified.as_deref());
            // One that could not be reached waits until the round is over:
            // if nothing could be, it is the connection and not the feed.
            if outcome.as_ref().is_err_and(|e| e.0.starts_with(UNREACHED)) {
                unreached.push((feed.id, outcome));
                continue;
            }
            reached = true;
            let _ = net::keep(&mut self.library(), &feed.id, outcome);
            self.fetch_cover(&feed.id);
        }
        if !any {
            return;
        }
        let long_dark = {
            let mut work = self.work();
            if reached || unreached.is_empty() {
                work.dark = None;
            } else if work.dark.is_none() {
                work.dark = Some(Instant::now());
            }
            work.dark.is_some_and(|since| since.elapsed() >= DARK_FOR)
        };
        if reached || long_dark {
            for (id, outcome) in unreached {
                let _ = net::keep(&mut self.library(), &id, outcome);
            }
        } else {
            // No connection: nothing is noted against any feed, and they
            // are tried again soon, not after the full wait.
            let soon = Instant::now().checked_sub(every.min(FAILED_RETRY).max(DARK_RETRY).saturating_sub(DARK_RETRY));
            let mut work = self.work();
            for (id, _) in unreached {
                match soon {
                    Some(at) => work.tried.insert(id, at),
                    None => work.tried.remove(&id),
                };
            }
        }
        self.changed();
    }

    /// Fetch one article whole from its site, now, because it was asked for.
    fn whole(&self, key: &str) -> Reply {
        let (key, link) = {
            let library = self.library();
            let e = plain(library.entry(key))?;
            (e.key, e.link.ok_or("that has no page of its own to fetch")?)
        };
        match net::whole(&link) {
            Ok(article) => {
                plain(self.library().store_whole(&key, &article))?;
                Ok(Value::Null)
            }
            Err(e) => {
                let _ = self.library().note_whole_failed(&key);
                Err(e.0)
            }
        }
    }

    /// Fetch whole the new articles of feeds set so, a few at a time.
    fn fetch_wholes(&self) {
        let Ok(wanted) = self.library().wholes_wanted() else { return };
        for (key, link) in wanted {
            let _ = match net::whole(&link) {
                Ok(article) => self.library().store_whole(&key, &article),
                Err(_) => self.library().note_whole_failed(&key),
            };
            self.changed();
        }
    }

    /// Remove what the shelves say should go, then download what they ask
    /// for, one at a time, while there is room.
    /// A web page kept as an episode's sound is not sound: found in use,
    /// where a feed had named a page that plays the episode. Such a file
    /// is removed, once each time the app runs, and so is fetched again
    /// from wherever the feed now says the sound is.
    fn drop_pages_kept_as_sound(&self) {
        if std::mem::replace(&mut self.work().swept, true) {
            return;
        }
        let Ok(held) = self.library().held_sound() else { return };
        for one in held {
            let Some(file) = one.files.first() else { continue };
            let mut head = [0u8; 256];
            let Ok(n) = std::fs::File::open(self.downloads().join(file)).and_then(|mut f| std::io::Read::read(&mut f, &mut head)) else { continue };
            let start = String::from_utf8_lossy(&head[..n]).trim_start_matches('\u{feff}').trim_start().to_ascii_lowercase();
            if start.starts_with("<!doctype html") || start.starts_with("<html") {
                self.remove_file(&one);
            }
        }
    }

    fn run_downloads(&self) {
        self.drop_pages_kept_as_sound();
        loop {
            let Ok(plan) = self.library().download_plan() else { return };
            for held in &plan.remove {
                self.remove_file(held);
            }
            // On a connection paid for by the amount used, only what was
            // asked for by hand comes, unless this device is set otherwise.
            let hold = self.work().metered == Some(true)
                && self.library().device_setting("mobile-downloads").unwrap_or(0.0) == 0.0;
            let want = plan.fetch.iter().find(|w| w.by_hand || !hold);
            {
                let for_wifi = hold && want.is_none() && !plan.fetch.is_empty();
                let mut work = self.work();
                if work.for_wifi != for_wifi {
                    work.for_wifi = for_wifi;
                    work.changed += 1;
                }
            }
            let Some(want) = want else {
                self.work().no_room = false;
                return;
            };
            if self.work().until.is_some_and(|until| Instant::now() >= until) {
                return;
            }
            // Room: what is spare goes first, oldest first.
            let (space, mut used) = {
                let library = self.library();
                let megabytes = library.device_setting("download-space").unwrap_or(0.0);
                ((megabytes * 1_000_000.0) as u64, library.downloads_held().map_or(0, |(_, bytes)| bytes))
            };
            for held in &plan.spare {
                if used < space {
                    break;
                }
                if self.remove_file(held) {
                    used = used.saturating_sub(held.bytes);
                }
            }
            if used >= space {
                let mut work = self.work();
                if !work.no_room {
                    work.no_room = true;
                    work.changed += 1;
                }
                return;
            }

            let Some(address) = &want.address else {
                self.fetch_article(&want.key, want.pictures);
                continue;
            };
            let name = format!("{}.{}", want.key, ending(address, want.kind.as_deref()));
            {
                let mut work = self.work();
                work.no_room = false;
                work.stop = None;
                work.downloading = Some((want.key.clone(), 0, None));
                work.changed += 1;
            }
            let outcome = net::download(address, &self.downloads().join(&name), &mut |got, expected| {
                let mut work = self.work();
                work.downloading = Some((want.key.clone(), got, expected));
                let in_time = work.until.is_none_or(|until| Instant::now() < until);
                in_time && work.stop.as_deref() != Some(want.key.as_str())
            });
            let out_of_time = outcome.is_err() && self.work().until.is_some_and(|until| Instant::now() >= until);
            if out_of_time {
                // Nothing is noted against it: it is begun again next time.
                self.done_downloading();
                return;
            }
            let stopped = self.work().stop.take().as_deref() == Some(want.key.as_str());
            {
                let mut library = self.library();
                let _ = match (&outcome, stopped) {
                    (Ok(_), true) => {
                        // Removed by hand just as it finished.
                        let _ = std::fs::remove_file(self.downloads().join(&name));
                        Ok(())
                    }
                    (Ok(bytes), false) => library.note_download(&want.key, &name, *bytes),
                    (Err(_), true) => Ok(()),
                    (Err(e), false) => library.note_download_failed(&want.key, &e.0),
                };
            }
            let mut work = self.work();
            work.downloading = None;
            work.changed += 1;
        }
    }

    /// Bring an article onto this device, all of it: the whole of its
    /// words where the feed gave only an opening, and its pictures. Each
    /// site is asked once, ahead of time, and not again.
    fn fetch_article(&self, key: &str, with_pictures: bool) {
        {
            let mut work = self.work();
            work.downloading = Some((key.to_string(), 0, None));
            work.changed += 1;
        }
        let mut unreachable = false;
        let Some(mut e) = self.library().entry(key).ok() else {
            let _ = self.library().note_download_failed(key, "it is no longer there");
            return self.done_downloading();
        };
        // An opening only? Fetch its page, and keep what is picked out if
        // there is plainly more of it.
        let given = word_count(e.content.as_deref().or(e.summary.as_deref()).unwrap_or(""));
        if let (None, Some(link), true) = (&e.whole, &e.link, given < AN_OPENING) {
            match net::whole(link) {
                Ok(article) if word_count(&article) >= given * 2 => {
                    if self.library().store_whole(key, &article).is_ok() {
                        e.whole = Some(article);
                    }
                }
                Ok(_) => {}
                Err(e) => unreachable = net::unreachable(&e),
            }
        }
        let words = e.whole.as_deref().or(e.content.as_deref()).or(e.summary.as_deref()).unwrap_or("");
        let html = safe_html(words, e.link.as_deref());
        let mut pictures = Vec::new();
        let mut total = 0u64;
        let addresses = if with_pictures { picture_addresses(&html) } else { Vec::new() };
        for address in addresses.into_iter().take(MOST_PICTURES) {
            let page = match net::get(&address, None, None) {
                Ok(Some(page)) => page,
                Ok(None) => continue,
                Err(e) => {
                    unreachable |= net::unreachable(&e);
                    continue;
                }
            };
            // Only what is truly a picture is kept, under an ending that says which kind.
            let Some(ending) = picture_ending(&page.body) else { continue };
            let name = format!("{key}-{}.{ending}", pictures.len());
            if std::fs::write(self.downloads().join(&name), &page.body).is_err() {
                continue;
            }
            total += page.body.len() as u64;
            pictures.push((address, name));
            self.work().downloading = Some((key.to_string(), total, None));
        }
        // Nothing came and something could not be reached: most likely no
        // connection. Say so and try again later, not call it done.
        let _ = if unreachable && pictures.is_empty() && e.whole.is_none() {
            self.library().note_download_failed(key, "its site could not be reached")
        } else {
            self.library().note_pictures(key, &pictures, total)
        };
        self.done_downloading();
    }

    fn done_downloading(&self) {
        let mut work = self.work();
        work.downloading = None;
        work.changed += 1;
    }

    /// Remove a download's files, unless it is being played. Says whether
    /// it went.
    fn remove_file(&self, held: &foolscap_core::library::Held) -> bool {
        if self.work().served.get(&held.key).is_some_and(|at| at.elapsed() < IN_USE) {
            return false;
        }
        for file in &held.files {
            let _ = std::fs::remove_file(self.downloads().join(file));
        }
        let gone = self.library().note_download_removed(&held.key).is_ok();
        self.changed();
        gone
    }

    /// Take a download off this device because the person said so.
    fn download_remove(&self, key: &str) -> Reply {
        let (key, files) = {
            let mut library = self.library();
            let key = plain(library.entry(key))?.key;
            let files = plain(library.refuse_download(&key))?;
            (key, files)
        };
        {
            let mut work = self.work();
            if work.downloading.as_ref().is_some_and(|(k, ..)| *k == key) {
                work.stop = Some(key.clone());
            }
            work.served.remove(&key);
        }
        for file in files {
            let _ = std::fs::remove_file(self.downloads().join(file));
        }
        Ok(Value::Null)
    }

    /// What the work behind the scenes is doing.
    fn status(&self) -> Reply {
        let work = self.work();
        Ok(json!({
            "changed": work.changed,
            "downloading": work.downloading.as_ref().map(|(key, got, of)| json!({ "key": key, "got": got, "of": of })),
            "noRoom": work.no_room,
            "forWifi": work.for_wifi,
        }))
    }

    /// This device's own settings, and what its downloads take.
    fn device(&self) -> Reply {
        let library = self.library();
        let mut settings = serde_json::Map::new();
        for (name, ..) in foolscap_core::library::DEVICE_SETTINGS {
            settings.insert(name.to_string(), json!(plain(library.device_setting(name))?));
        }
        let (count, bytes) = plain(library.downloads_held())?;
        let metered = self.work().metered;
        Ok(json!({ "settings": settings, "downloads": { "count": count, "bytes": bytes }, "metered": metered }))
    }

    /// Fetch a feed's cover if it wants one, with the library let go. A
    /// cover that cannot be had is not a failure worth telling anyone.
    fn fetch_cover(&self, feed: &str) {
        let Ok(Some(wanted)) = self.library().cover_wanted(feed) else { return };
        let found = net::cover(wanted.image.as_deref(), wanted.site.as_deref(), &wanted.address);
        let _ = self.library().store_cover(feed, wanted.image.as_deref(), found.as_ref().map(|(p, _)| p.as_slice()));
    }

    /// The covers of the feeds asked for, each as a picture the page can
    /// show without fetching anything.
    fn covers(&self, args: &Value) -> Reply {
        let library = self.library();
        let mut out = serde_json::Map::new();
        for id in args["feeds"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            if let Some(picture) = plain(library.cover(id))? {
                let encoded = base64::engine::general_purpose::STANDARD.encode(picture);
                out.insert(id.to_string(), json!(format!("data:image/png;base64,{encoded}")));
            }
        }
        Ok(Value::Object(out))
    }
}

fn settings(shelf: &Shelf) -> Value {
    serde_json::to_value(shelf).unwrap_or(Value::Null)
}

/// What a feed says about itself, as plain words of a sensible length.
fn about(description: &str) -> String {
    let words = feed::plain_text(description);
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    match words.char_indices().nth(600) {
        Some((at, _)) => format!("{}…", words[..at].trim_end()),
        None => words,
    }
}

/// A shelf's entries, in its own order, as one line for each feed: how
/// many wait, and the one that is next. The feed being worked through
/// comes first, then those heard from most lately.
fn by_feed(entries: &[Entry], shelf: &Shelf) -> Value {
    struct Group<'a> {
        feed: &'a str,
        title: &'a str,
        waiting: usize,
        part: Option<&'a Entry>,
        first: Option<&'a Entry>,
        heard: i64,
    }
    let mut groups: Vec<Group> = Vec::new();
    for e in entries {
        let at = match groups.iter().position(|g| g.feed == e.feed) {
            Some(at) => at,
            None => {
                groups.push(Group { feed: &e.feed, title: &e.feed_title, waiting: 0, part: None, first: None, heard: 0 });
                groups.len() - 1
            }
        };
        let group = &mut groups[at];
        group.heard = group.heard.max(e.last_finished.unwrap_or(0));
        // What was there before the feed was followed waits only where
        // finished things stay.
        if e.done || (e.before && shelf.finished != Finished::Stays && !e.pinned) {
            continue;
        }
        group.waiting += 1;
        if e.position > 0.0 && group.part.is_none() {
            group.part = Some(e);
        }
        if group.first.is_none() {
            group.first = Some(e);
        }
    }
    groups.sort_by(|a, b| {
        (b.part.is_some(), b.waiting > 0, b.heard).cmp(&(a.part.is_some(), a.waiting > 0, a.heard)).then(a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    groups
        .iter()
        .map(|g| json!({ "feed": g.feed, "title": g.title, "waiting": g.waiting, "next": g.part.or(g.first).map(line) }))
        .collect()
}

/// An entry as a line in a list.
fn line(e: &Entry) -> Value {
    json!({
        "key": e.key, "title": e.title, "feed": e.feed, "feedTitle": e.feed_title,
        "shelf": e.shelf, "kept": e.kept, "published": e.published,
        "audio": e.audio.is_some(), "seconds": e.seconds,
        "whole": e.has_whole, "downloaded": e.downloaded, "asked": e.asked, "stuck": e.stuck, "pinned": e.pinned,
        "done": e.done, "before": e.before, "position": e.position, "times": e.times, "lastFinished": e.last_finished,
    })
}

/// The ending for a downloaded file: the address's own if it is one a
/// player knows, else by the kind the feed gave.
fn ending(address: &str, kind: Option<&str>) -> &'static str {
    const KNOWN: [&str; 7] = ["mp3", "m4a", "ogg", "opus", "aac", "wav", "flac"];
    let path = address.split(['?', '#']).next().unwrap_or("").to_lowercase();
    if let Some(found) = KNOWN.iter().find(|k| path.ends_with(&format!(".{k}"))) {
        return found;
    }
    match kind.unwrap_or("") {
        k if k.contains("mp4") || k.contains("m4a") => "m4a",
        k if k.contains("ogg") => "ogg",
        k if k.contains("opus") => "opus",
        k if k.contains("wav") => "wav",
        k if k.contains("flac") => "flac",
        k if k.contains("aac") => "aac",
        _ => "mp3",
    }
}

/// Fewer words than this from a feed may be only the opening of an article.
const AN_OPENING: usize = 250;

/// How many words are in some HTML, leaving its tags out.
fn word_count(html: &str) -> usize {
    let mut text = String::with_capacity(html.len());
    let mut inside = false;
    for c in html.chars() {
        match c {
            '<' => inside = true,
            '>' => {
                inside = false;
                text.push(' ');
            }
            c if !inside => text.push(c),
            _ => {}
        }
    }
    text.split_whitespace().count()
}

/// At most this many pictures are kept for one article.
const MOST_PICTURES: usize = 60;

/// The addresses of the pictures in an article's words, once made safe:
/// each once, in the order they come.
fn picture_addresses(safe: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = safe;
    while let Some(at) = rest.find("<img") {
        rest = &rest[at + 4..];
        let tag = &rest[..rest.find('>').unwrap_or(rest.len())];
        // The cleaner writes every attribute the same way: name="value".
        let Some(start) = tag.find(" src=\"") else { continue };
        let value = &tag[start + 6..];
        let address = value[..value.find('"').unwrap_or(value.len())].replace("&amp;", "&");
        if (address.starts_with("https://") || address.starts_with("http://")) && !out.contains(&address) {
            out.push(address);
        }
    }
    out
}

/// The file ending for a picture, told from what it holds and not from
/// what it is called. `None` if it is not a picture a page can show.
fn picture_ending(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [0xff, 0xd8, 0xff, ..] => Some("jpg"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        [_, _, _, _, b'f', b't', b'y', b'p', b'a', b'v', b'i', ..] => Some("avif"),
        _ => None,
    }
}

fn kind_of(file: &str) -> &'static str {
    match file.rsplit('.').next().unwrap_or("") {
        "png" => "image/png",
        "jpg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "m4a" => "audio/mp4",
        "ogg" | "opus" => "audio/ogg",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "aac" => "audio/aac",
        _ => "audio/mpeg",
    }
}

/// Hand downloaded audio to the player. The page's player takes an
/// address, so the files are served on this machine only (the loopback
/// address), on a port picked afresh each time, under a path that has to
/// be known: a long random word made at start. Only downloads are served,
/// looked up by their entry, never a path from the request.
fn serve_files(shell: Arc<Shell>) -> std::io::Result<String> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let word = format!("{}{}", foolscap_core::random_id(), foolscap_core::random_id());
    let base = format!("http://127.0.0.1:{}/{word}/", listener.local_addr()?.port());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let (shell, word) = (shell.clone(), word.clone());
            std::thread::spawn(move || {
                let _ = serve_file(stream, &shell, &word);
            });
        }
    });
    Ok(base)
}

fn serve_file(mut stream: TcpStream, shell: &Shell, word: &str) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(20)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    let mut range = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.eq_ignore_ascii_case("range") {
                range = Some(value.trim().to_string());
            }
        }
    }
    let mut parts = request.split_whitespace();
    let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let refuse = |stream: &mut TcpStream| {
        stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
    };
    // The entry, and for one of an article's pictures, which.
    let named = path.strip_prefix('/').and_then(|p| p.strip_prefix(word)).and_then(|p| p.strip_prefix('/'));
    let wants_clip = named.is_some_and(|n| n.ends_with("/clip"));
    let (key, which) = match named.and_then(|n| n.split_once('/')) {
        Some((key, n)) => (Some(key), n.parse::<usize>().ok()),
        None => (named, None),
    };
    let wants_picture = named.is_some_and(|n| n.contains('/'));
    let Some(key) = key.filter(|k| !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric())) else {
        return refuse(&mut stream);
    };
    if method != "GET" && method != "HEAD" {
        return refuse(&mut stream);
    }
    let name = match (wants_picture, which) {
        _ if wants_clip => shell.library().clip(key).ok().and_then(|c| c.file),
        (true, Some(n)) => shell.library().pictures(key).ok().and_then(|p| p.into_iter().nth(n)).map(|(_, file)| file),
        (true, None) => None,
        (false, _) => shell.library().download_file(key).ok().flatten(),
    };
    let Some(name) = name else {
        return refuse(&mut stream);
    };
    let Ok(mut file) = std::fs::File::open(shell.downloads().join(&name)) else {
        return refuse(&mut stream);
    };
    shell.work().served.insert(key.to_string(), Instant::now());
    let length = file.metadata()?.len();
    let last = length.saturating_sub(1);
    // Players ask for part of a file when seeking.
    let wanted = range.as_deref().and_then(|r| r.strip_prefix("bytes=")).and_then(|r| {
        let (from, to) = r.split_once('-')?;
        let from: u64 = from.trim().parse().ok()?;
        let to: u64 = to.trim().parse().unwrap_or(last).min(last);
        (from <= to).then_some((from, to))
    });
    let (status, from, to, extra) = match wanted {
        Some((from, to)) => ("206 Partial Content", from, to, format!("Content-Range: bytes {from}-{to}/{length}\r\n")),
        None => ("200 OK", 0, last, String::new()),
    };
    let count = if length == 0 { 0 } else { to - from + 1 };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {}\r\nContent-Length: {count}\r\nAccept-Ranges: bytes\r\n{extra}Connection: close\r\n\r\n",
        kind_of(&name)
    )?;
    if method == "GET" && count > 0 {
        file.seek(SeekFrom::Start(from))?;
        std::io::copy(&mut file.take(count), &mut stream)?;
    }
    Ok(())
}

/// A feed's HTML with everything that could act removed: scripts, styles,
/// forms, frames and event handlers go; words, links and pictures stay.
/// Addresses given relative to the entry's page are made whole.
pub fn safe_html(html: &str, page: Option<&str>) -> String {
    let mut cleaner = ammonia::Builder::default();
    if let Some(base) = page.and_then(|p| ammonia::Url::parse(p).ok()) {
        cleaner.url_relative(ammonia::UrlRelative::RewriteWithBase(base));
    }
    cleaner.add_allowed_classes("p", &[EMBEDDED]);
    // Before the cleaning, so that what is put in is cleaned with the rest.
    cleaner.clean(&frames_as_links(html)).to_string()
}

/// The class of a paragraph standing where something was embedded.
const EMBEDDED: &str = "embedded";

/// A frame (a video, most often) is never shown: it is someone else's
/// page running inside this one. In its place goes a link to what it
/// held, to open in the browser or the app that plays it.
fn frames_as_links(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len());
    let mut at = 0;
    while let Some(found) = lower[at..].find("<iframe") {
        let start = at + found;
        out.push_str(&html[at..start]);
        let Some(tag_end) = lower[start..].find('>').map(|n| start + n + 1) else {
            at = html.len();
            break;
        };
        let tag = &html[start..tag_end];
        // To the end of the frame, whatever it holds.
        at = lower[tag_end..].find("</iframe>").map_or(tag_end, |n| tag_end + n + "</iframe>".len());
        if let Some((address, words)) = attribute(tag, "src").and_then(|src| embedded(&src)) {
            let address = address.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;");
            out.push_str(&format!("<p class=\"{EMBEDDED}\"><a href=\"{address}\">{words}</a></p>"));
        }
    }
    out.push_str(&html[at..]);
    out
}

/// One attribute of a tag as written, with `&amp;` read back.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(found) = lower[from..].find(name) {
        let begin = from + found;
        from = begin + name.len();
        let before = lower[..begin].chars().next_back()?;
        let rest = tag[from..].trim_start();
        if !before.is_whitespace() || !rest.starts_with('=') {
            continue;
        }
        let value = rest[1..].trim_start();
        let quote = value.chars().next()?;
        let value = if quote == '"' || quote == '\'' {
            &value[1..1 + value[1..].find(quote)?]
        } else {
            value.split(|c: char| c.is_whitespace() || c == '>').next()?
        };
        return Some(value.replace("&amp;", "&"));
    }
    None
}

/// Where a frame's address leads for a person, and the words for it.
fn embedded(src: &str) -> Option<(String, String)> {
    let src = src.trim();
    let whole = if src.starts_with("//") { format!("https:{src}") } else { src.to_string() };
    let url = ammonia::Url::parse(&whole).ok().filter(|u| matches!(u.scheme(), "http" | "https"))?;
    let host = url.host_str()?.trim_start_matches("www.").to_string();
    let last = url.path_segments().and_then(|mut s| s.next_back()).unwrap_or("").to_string();
    let id_like = !last.is_empty() && last.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    Some(match host.as_str() {
        "youtube.com" | "youtube-nocookie.com" if url.path().starts_with("/embed/") && id_like && last != "videoseries" => {
            (format!("https://www.youtube.com/watch?v={last}"), "Watch the video on YouTube".to_string())
        }
        "youtube.com" | "youtube-nocookie.com" | "youtu.be" => (whole, "Watch the video on YouTube".to_string()),
        "player.vimeo.com" if id_like => (format!("https://vimeo.com/{last}"), "Watch the video on Vimeo".to_string()),
        _ => (whole, format!("Open what was embedded here, from {host}")),
    })
}

#[cfg(test)]
mod tests {
    use super::{picture_addresses, picture_ending, safe_html, word_count};

    #[test]
    fn an_articles_pictures_are_found_in_its_words() {
        let safe = safe_html(
            r#"<p>One <img src="/a.png?x=1&amp;y=2" alt="src=&quot;no&quot;"> two <img src="https://cdn.example.net/b.jpg">
               <img src="/a.png?x=1&amp;y=2"> <img alt="none"> <img src="data:image/png;base64,AAAA"></p>"#,
            Some("https://blog.example.net/posts/one"),
        );
        assert_eq!(
            picture_addresses(&safe),
            ["https://blog.example.net/a.png?x=1&y=2", "https://cdn.example.net/b.jpg"]
        );
        assert_eq!(picture_ending(b"\x89PNG\r\n\x1a\n...."), Some("png"));
        assert_eq!(picture_ending(b"\xff\xd8\xff\xe0...."), Some("jpg"));
        assert_eq!(picture_ending(b"<svg onload=steal()>"), None);
        assert_eq!(picture_ending(b"<html>Not found</html>"), None);
        assert_eq!(word_count("<p>One two<br>three</p><img alt=\"not these words\">"), 3);
    }

    #[test]
    fn what_could_act_is_removed_and_the_words_stay() {
        let dirty = r#"<p onclick="steal()">Hello <b>there</b></p><script>steal()</script>
            <img src="/pic.png" onerror="steal()"><a href="javascript:steal()">x</a>
            <iframe src="https://evil.example"></iframe><style>p{display:none}</style>
            <a href="next">next</a>"#;
        let clean = safe_html(dirty, Some("https://blog.example.net/posts/one"));
        assert!(clean.contains("<p>Hello <b>there</b></p>"));
        assert!(clean.contains(r#"src="https://blog.example.net/pic.png""#));
        assert!(clean.contains(r#"href="https://blog.example.net/posts/next""#));
        for gone in ["script", "steal", "iframe", "onclick", "onerror", "javascript", "style"] {
            assert!(!clean.contains(gone), "{gone} survived: {clean}");
        }
        // The frame is not shown, and what it held is a link in its place.
        assert!(clean.contains(r#"<p class="embedded"><a href="https://evil.example" rel="noopener noreferrer">Open what was embedded here, from evil.example</a></p>"#), "{clean}");
    }

    #[test]
    fn a_video_in_a_frame_becomes_a_link_to_watch_it() {
        // Found in use: an article with a YouTube video in it showed nothing there.
        let clean = safe_html(
            r#"<p>Before</p><IFRAME width="560" src="https://www.youtube.com/embed/dQw4w9WgXcQ?feature=oembed&amp;rel=0" allowfullscreen>no frames</IFRAME><p>After</p>
               <iframe src='//player.vimeo.com/video/76979871'></iframe>
               <iframe src="javascript:steal()"></iframe><iframe></iframe><iframe src="https://x.example/a&quot;onmouseover=&quot;steal()">"#,
            None,
        );
        assert!(clean.contains(r#"<p>Before</p><p class="embedded"><a href="https://www.youtube.com/watch?v=dQw4w9WgXcQ" rel="noopener noreferrer">Watch the video on YouTube</a></p><p>After</p>"#), "{clean}");
        assert!(clean.contains(r#"<a href="https://vimeo.com/76979871" rel="noopener noreferrer">Watch the video on Vimeo</a>"#), "{clean}");
        for gone in ["iframe", "IFRAME", "no frames", "javascript", "onmouseover=\"steal", "allowfullscreen"] {
            assert!(!clean.contains(gone), "{gone} survived: {clean}");
        }
    }
}
