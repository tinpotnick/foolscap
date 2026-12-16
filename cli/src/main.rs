//! Foolscap on the command line: the core with nothing in front of it.
//! For trying the core out and for tests, not a finished way to listen.

use clap::{Parser, Subcommand};
use foolscap_core::library::{Library, Scope};
use foolscap_core::{feed, net, opml, Entry, Error};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "foolscap", version, about = "A podcast player and feed reader that is yours")]
struct Args {
    /// The folder holding this device's store. Otherwise $FOOLSCAP_DIR,
    /// otherwise ~/.local/share/foolscap.
    #[arg(short = 'C', global = true)]
    dir: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Follow a feed. The address can be the feed's or its site's.
    Add {
        address: String,
        /// The shelf to put it on.
        #[arg(long, default_value = "News")]
        shelf: String,
    },
    /// What is followed.
    Feeds,
    /// Stop following a feed.
    Remove { feed: String },
    /// Put a feed on another shelf.
    Move { feed: String, shelf: String },
    /// Fetch what is new, from one feed or all of them.
    Refresh { feed: Option<String> },
    /// What is on a shelf or in a feed. With nothing named, every shelf.
    List {
        shelf_or_feed: Option<String>,
        /// Include finished things on shelves where they go away.
        #[arg(long)]
        all: bool,
        /// How many to show.
        #[arg(short = 'n', default_value_t = 15)]
        count: usize,
    },
    /// One entry in full.
    Show { entry: String },
    /// Mark an entry as heard or read to the end.
    Done { entry: String },
    /// Mark an entry as new again.
    New { entry: String },
    /// Record where playback of an entry stopped, in seconds.
    Position { entry: String, seconds: f64 },
    /// Put one entry on a shelf, apart from its feed.
    Keep { entry: String, shelf: String },
    /// Put a kept entry back with its feed.
    Unkeep { entry: String },
    /// The shelves and how each treats what is on it.
    Shelves,
    /// Make, change or remove a shelf.
    Shelf {
        #[command(subcommand)]
        what: ShelfCommand,
    },
    /// Follow every feed in an OPML file (as other players export).
    Import {
        file: PathBuf,
        #[arg(long, default_value = "News")]
        shelf: String,
        /// Do not fetch the feeds afterwards.
        #[arg(long)]
        no_fetch: bool,
    },
    /// Write everything followed as OPML.
    Export {
        #[arg(short)]
        output: Option<PathBuf>,
    },
    /// Write everything that is yours as one file: what is followed,
    /// shelves, what was heard, clips. Not downloads.
    Backup {
        #[arg(short)]
        output: PathBuf,
    },
    /// Bring a backup in. It adds to what is here and takes nothing away.
    Restore {
        file: PathBuf,
        /// Do not fetch the feeds afterwards.
        #[arg(long)]
        no_fetch: bool,
    },
    /// This device, and how many changes it holds from each device.
    Status,
}

#[derive(Subcommand)]
enum ShelfCommand {
    Add { name: String },
    /// Change one setting, for example: shelf set Study speed 0.7
    Set { shelf: String, setting: String, value: String },
    Remove { shelf: String },
}

fn main() {
    let args = Args::parse();
    if let Err(e) = run(args) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(args: Args) -> Result<(), Error> {
    let dir = args
        .dir
        .or_else(|| std::env::var_os("FOOLSCAP_DIR").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share/foolscap")))
        .ok_or_else(|| Error("no folder to keep the store in; give one with -C".into()))?;
    std::fs::create_dir_all(&dir).map_err(|e| Error(format!("could not make {}: {e}", dir.display())))?;
    let mut library = Library::open(&dir.join("foolscap.db"))?;

    match args.command {
        Command::Add { address, shelf } => {
            let shelf = library.shelf(&shelf)?;
            let id = net::subscribe(&mut library, &address, &shelf.id)?;
            let feed = library.feed(&id)?;
            let entries = library.entries(Scope::Feed(&id), true)?;
            let audio = entries.iter().filter(|e| e.audio.is_some()).count();
            println!("Following {} on {}.", feed.title, library.shelf(&feed.shelf)?.name);
            println!("{} entries, {} with audio.  {}", entries.len(), audio, feed.address);
        }
        Command::Feeds => {
            let feeds = library.feeds()?;
            if feeds.is_empty() {
                println!("Nothing followed yet. Try: foolscap add <address>");
            }
            for shelf in library.shelves()? {
                let on: Vec<_> = feeds.iter().filter(|f| f.shelf == shelf.id).collect();
                if on.is_empty() {
                    continue;
                }
                println!("{}", shelf.name);
                for f in on {
                    println!("  {}  {}", &f.id[..8], f.title);
                    if let Some(p) = &f.problem {
                        println!("            last fetch failed: {p}");
                    }
                }
            }
        }
        Command::Remove { feed } => {
            let f = library.feed(&feed)?;
            library.unsubscribe(&f.id)?;
            println!("No longer following {}.", f.title);
        }
        Command::Move { feed, shelf } => {
            let f = library.feed(&feed)?;
            let s = library.shelf(&shelf)?;
            library.move_feed(&f.id, &s.id)?;
            println!("{} is now on {}.", f.title, s.name);
        }
        Command::Refresh { feed } => {
            let feeds = match feed {
                Some(f) => vec![library.feed(&f)?],
                None => library.feeds()?,
            };
            refresh(&mut library, feeds.iter().map(|f| (f.id.as_str(), f.title.as_str())));
        }
        Command::List { shelf_or_feed, all, count } => match shelf_or_feed {
            None => {
                for shelf in library.shelves()? {
                    let entries = library.entries(Scope::Shelf(&shelf.id), all)?;
                    print_list(&shelf.name, &entries, count.min(5), true);
                }
            }
            Some(name) => match library.shelf(&name) {
                Ok(shelf) => {
                    let entries = library.entries(Scope::Shelf(&shelf.id), all)?;
                    print_list(&shelf.name, &entries, count, true);
                }
                Err(no_shelf) => {
                    let Ok(f) = library.feed(&name) else { return Err(no_shelf) };
                    let entries = library.entries(Scope::Feed(&f.id), all)?;
                    print_list(&f.title, &entries, count, false);
                }
            },
        },
        Command::Show { entry } => {
            let e = library.entry(&entry)?;
            println!("{}", e.title);
            println!("{}  ·  {}  ·  on {}", e.feed_title, date(e.published), library.shelf(&e.shelf)?.name);
            if let Some(a) = &e.audio {
                println!("audio  {}  {}", length(e.seconds), a);
            }
            if let Some(l) = &e.link {
                println!("link   {l}");
            }
            println!("{}", marks(&e).trim());
            let body = e.content.as_deref().or(e.summary.as_deref()).unwrap_or("");
            if !body.is_empty() {
                println!("\n{}", feed::plain_text(body));
            }
        }
        Command::Done { entry } => {
            let e = library.entry(&entry)?;
            library.finish(&e.key)?;
            let times = library.entry(&e.key)?.times;
            println!("Finished: {}{}", e.title, if times > 1 { format!("  (×{times})") } else { String::new() });
        }
        Command::New { entry } => {
            let e = library.entry(&entry)?;
            library.mark_new(&e.key)?;
            println!("New again: {}", e.title);
        }
        Command::Position { entry, seconds } => {
            let e = library.entry(&entry)?;
            library.set_position(&e.key, seconds)?;
            println!("{} stopped at {}.", e.title, length(Some(seconds as i64)));
        }
        Command::Keep { entry, shelf } => {
            let e = library.entry(&entry)?;
            let s = library.shelf(&shelf)?;
            library.keep(&e.key, &s.id)?;
            println!("{} is on {}.", e.title, s.name);
        }
        Command::Unkeep { entry } => {
            let e = library.entry(&entry)?;
            library.unkeep(&e.key)?;
            println!("{} is back with {}.", e.title, e.feed_title);
        }
        Command::Shelves => {
            for shelf in library.shelves()? {
                println!("{}", shelf.name);
                for (setting, value) in Library::shelf_settings(&shelf) {
                    if setting != "name" {
                        println!("  {setting:<15} {value}");
                    }
                }
            }
        }
        Command::Shelf { what } => match what {
            ShelfCommand::Add { name } => {
                let s = library.add_shelf(&name)?;
                println!("Made the shelf {}.", s.name);
            }
            ShelfCommand::Set { shelf, setting, value } => {
                let s = library.shelf(&shelf)?;
                library.set_shelf(&s.id, &setting, &value)?;
                println!("{}: {setting} is now {}.", s.name, value.trim());
            }
            ShelfCommand::Remove { shelf } => {
                let s = library.shelf(&shelf)?;
                library.remove_shelf(&s.id)?;
                println!("Removed the shelf {}.", s.name);
            }
        },
        Command::Import { file, shelf, no_fetch } => {
            let text = std::fs::read_to_string(&file)
                .map_err(|e| Error(format!("could not read {}: {e}", file.display())))?;
            let s = library.shelf(&shelf)?;
            let added = opml::import(&mut library, &text, &s.id)?;
            println!("Now following {} more, on {}.", added.len(), s.name);
            if !no_fetch {
                let feeds: Vec<_> = added.iter().filter_map(|id| library.feed(id).ok()).collect();
                refresh(&mut library, feeds.iter().map(|f| (f.id.as_str(), f.title.as_str())));
            }
        }
        Command::Export { output } => {
            let text = opml::export(&library)?;
            match output {
                Some(path) => {
                    std::fs::write(&path, text)
                        .map_err(|e| Error(format!("could not write {}: {e}", path.display())))?;
                    println!("Wrote {}.", path.display());
                }
                None => print!("{text}"),
            }
        }
        Command::Backup { output } => {
            std::fs::write(&output, foolscap_core::backup::write(&library)?)
                .map_err(|e| Error(format!("could not write {}: {e}", output.display())))?;
            println!("Wrote {}. Keep it somewhere other than this device.", output.display());
        }
        Command::Restore { file, no_fetch } => {
            let text = std::fs::read_to_string(&file)
                .map_err(|e| Error(format!("could not read {}: {e}", file.display())))?;
            let taken = foolscap_core::backup::read(&mut library, &text)?;
            if taken.changes == 0 {
                println!("Everything in that backup was here already.");
            } else {
                println!("Brought in {} changes. Now following {} more.", taken.changes, taken.feeds.len());
            }
            if !no_fetch {
                let feeds: Vec<_> = taken.feeds.iter().filter_map(|id| library.feed(id).ok()).collect();
                refresh(&mut library, feeds.iter().map(|f| (f.id.as_str(), f.title.as_str())));
            }
        }
        Command::Status => {
            let store = library.store();
            println!("This device: {}", store.device());
            for (device, level) in store.levels()? {
                let me = if device == store.device() { "  (this one)" } else { "" };
                println!("  {device}  {level} changes{me}");
            }
        }
    }
    Ok(())
}

fn refresh<'a>(library: &mut Library, feeds: impl Iterator<Item = (&'a str, &'a str)>) {
    let (mut new, mut failed) = (0, 0);
    for (id, title) in feeds {
        match net::refresh(library, id) {
            Ok(0) => {}
            Ok(n) => {
                new += n;
                println!("  {n:>3} new  {title}");
            }
            Err(e) => {
                failed += 1;
                println!("  failed   {title}: {e}");
            }
        }
    }
    println!("{new} new.{}", if failed > 0 { format!(" {failed} could not be fetched.") } else { String::new() });
}

fn print_list(heading: &str, entries: &[Entry], count: usize, show_feed: bool) {
    println!("{heading}  ({})", entries.len());
    for e in entries.iter().take(count) {
        let from = if show_feed && !e.feed_title.is_empty() { format!("  — {}", e.feed_title) } else { String::new() };
        println!(
            "  {}  {:>6}  {:>6}  {}{}{}",
            &e.key[..8],
            date(e.published),
            if e.audio.is_some() { length(e.seconds) } else { "read".into() },
            e.title,
            from,
            marks(e)
        );
    }
    if entries.len() > count {
        println!("  … and {} more", entries.len() - count);
    }
}

/// What you have done with an entry, in a few marks.
fn marks(e: &Entry) -> String {
    let mut out = String::new();
    if e.done {
        out.push_str("  ✓");
    }
    if e.times > 1 {
        out.push_str(&format!("  ×{}", e.times));
    }
    if e.position > 0.0 && !e.done {
        out.push_str(&format!("  at {}", length(Some(e.position as i64))));
    }
    if e.kept {
        out.push_str("  (kept)");
    }
    out
}

fn length(seconds: Option<i64>) -> String {
    match seconds {
        None => "".into(),
        Some(s) if s >= 3600 => format!("{}h{:02}", s / 3600, (s % 3600) / 60),
        Some(s) if s >= 60 => format!("{}m", s / 60),
        Some(s) => format!("{s}s"),
    }
}

/// A date as "13 Dec", or "Dec 24" style with the year once it is old.
fn date(seconds: Option<i64>) -> String {
    let Some(s) = seconds else { return "".into() };
    // Days since 1970 to a calendar date (Howard Hinnant's method).
    let z = s.div_euclid(86400) + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + if month <= 2 { 1 } else { 0 };
    let names = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(s);
    if now - s > 300 * 86400 {
        format!("{} {}", names[(month - 1) as usize], year % 100)
    } else {
        format!("{day} {}", names[(month - 1) as usize])
    }
}
