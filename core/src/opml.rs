//! Subscriptions in and out, as OPML: the list of feeds every reader and
//! player can exchange.

use crate::library::Library;
use crate::{err, Result};
use quick_xml::events::Event;
use quick_xml::Reader;

/// A list as its file gives it: what it is called, who keeps it, and what
/// it names.
#[derive(Debug, Default)]
pub struct ListFile {
    pub title: String,
    pub keeper: Option<String>,
    pub items: Vec<Item>,
    /// How many more it named than are kept here.
    pub more: usize,
}

/// One thing a list names.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub title: String,
    pub address: String,
    pub site: Option<String>,
    pub about: Option<String>,
    /// Where a picture of it is kept, if the list says.
    pub picture: Option<String>,
    /// It is another list, not a feed.
    pub list: bool,
    /// The heading it sits under.
    pub under: Option<String>,
}

/// No list is kept longer than this. A file of tens of thousands of feeds
/// is a catalogue, not somebody's choice.
const LONGEST: usize = 2000;

/// Read a list from its file. `address` is where the file came from, so
/// that the lists it points to can be found when they are named by a
/// path alone.
///
/// A feed is an outline with `xmlUrl`. Another list is an outline of type
/// `include`, or one whose `url` ends in `.opml`. An outline with neither
/// is a heading for what is inside it.
pub fn read_list(text: &str, address: &str) -> Result<ListFile> {
    let base = url::Url::parse(address).ok();
    let whole = |given: &str| -> Option<String> {
        let found = match &base {
            Some(base) => base.join(given.trim()).ok()?,
            None => url::Url::parse(given.trim()).ok()?,
        };
        matches!(found.scheme(), "http" | "https").then(|| found.to_string())
    };
    let mut reader = Reader::from_str(text);
    let mut file = ListFile::default();
    let mut headings: Vec<Option<String>> = Vec::new();
    let mut in_head: Option<Vec<u8>> = None;
    let mut is_opml = false;
    loop {
        let event = reader.read_event();
        let opens = matches!(event, Ok(Event::Start(_)));
        match event {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name().as_ref().to_ascii_lowercase();
                match name.as_slice() {
                    b"opml" => is_opml = true,
                    b"title" | b"ownername" if opens && headings.is_empty() => in_head = Some(name),
                    b"outline" => {
                        let mut get: std::collections::HashMap<Vec<u8>, String> = Default::default();
                        for a in e.attributes().flatten() {
                            let value = a.unescape_value().map(|v| v.trim().to_string()).unwrap_or_default();
                            if !value.is_empty() {
                                get.insert(a.key.as_ref().to_ascii_lowercase(), value);
                            }
                        }
                        let title = get.get(b"title".as_slice()).or(get.get(b"text".as_slice())).cloned().unwrap_or_default();
                        let kind = get.get(b"type".as_slice()).map(|t| t.to_lowercase()).unwrap_or_default();
                        let points = get.get(b"url".as_slice()).filter(|u| {
                            kind == "include" || u.split(['?', '#']).next().unwrap_or("").to_lowercase().ends_with(".opml")
                        });
                        let named = match (get.get(b"xmlurl".as_slice()), points) {
                            (Some(feed), _) => whole(feed).map(|a| (a, false)),
                            (None, Some(list)) => whole(list).map(|a| (a, true)),
                            _ => None,
                        };
                        match named {
                            Some((address, list)) => {
                                if file.items.iter().any(|i| i.address == address) {
                                } else if file.items.len() >= LONGEST {
                                    file.more += 1;
                                } else {
                                    file.items.push(Item {
                                        title: if title.is_empty() { address.clone() } else { title },
                                        address,
                                        site: get.get(b"htmlurl".as_slice()).and_then(|s| whole(s)),
                                        about: get.get(b"description".as_slice()).cloned(),
                                        picture: get.get(b"imageurl".as_slice()).and_then(|s| whole(s)),
                                        list,
                                        under: headings.iter().rev().flatten().next().cloned(),
                                    });
                                }
                                if opens {
                                    headings.push(None);
                                }
                            }
                            None if opens => headings.push((!title.is_empty()).then_some(title)),
                            None => {}
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(t)) => {
                if let Some(name) = &in_head {
                    let words = t.unescape().map(|w| w.trim().to_string()).unwrap_or_default();
                    if name == b"title" && file.title.is_empty() {
                        file.title = words;
                    } else if name == b"ownername" && !words.is_empty() {
                        file.keeper = Some(words);
                    }
                }
            }
            Ok(Event::End(e)) => {
                in_head = None;
                if e.name().as_ref().eq_ignore_ascii_case(b"outline") {
                    headings.pop();
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(e) => return err(format!("that is not a list this app can read ({e})")),
        }
    }
    if !is_opml {
        return err("that address does not hold a list of feeds");
    }
    Ok(file)
}

/// The feeds named in an OPML file, as (title, address), in order.
pub fn read(text: &str) -> Result<Vec<(String, String)>> {
    let mut reader = Reader::from_str(text);
    let mut out: Vec<(String, String)> = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) if e.name().as_ref() == b"outline" => {
                let mut title = String::new();
                let mut address = String::new();
                for a in e.attributes().flatten() {
                    let value = a.unescape_value().map(|v| v.to_string()).unwrap_or_default();
                    match a.key.as_ref().to_ascii_lowercase().as_slice() {
                        b"xmlurl" => address = value,
                        b"title" => title = value,
                        b"text" if title.is_empty() => title = value,
                        _ => {}
                    }
                }
                let address = address.trim().to_string();
                if !address.is_empty() && !out.iter().any(|(_, a)| *a == address) {
                    out.push((title, address));
                }
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(e) => return err(format!("that is not an OPML file this app can read ({e})")),
        }
    }
    Ok(out)
}

/// Follow every feed in an OPML file, on one shelf. Nothing is fetched.
/// Returns the ids of the feeds that were not already followed.
pub fn import(library: &mut Library, text: &str, shelf: &str) -> Result<Vec<String>> {
    let already: Vec<String> = library.feeds()?.into_iter().map(|f| f.id).collect();
    let mut added = Vec::new();
    for (title, address) in read(text)? {
        let id = library.subscribe(&address, shelf)?;
        if !already.contains(&id) && !added.contains(&id) {
            library.suggest_title(&id, &title)?;
            added.push(id);
        }
    }
    Ok(added)
}

/// Everything followed, grouped by shelf.
pub fn export(library: &Library) -> Result<String> {
    let feeds = library.feeds()?;
    let mut out = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<opml version=\"2.0\">\n  <head>\n    <title>Foolscap</title>\n  </head>\n  <body>\n",
    );
    for shelf in library.shelves()? {
        let on_shelf: Vec<_> = feeds.iter().filter(|f| f.shelf == shelf.id).collect();
        if on_shelf.is_empty() {
            continue;
        }
        out.push_str(&format!("    <outline text=\"{}\">\n", escape(&shelf.name)));
        for f in on_shelf {
            out.push_str(&format!(
                "      <outline type=\"rss\" text=\"{0}\" title=\"{0}\" xmlUrl=\"{1}\"{2}/>\n",
                escape(&f.title),
                escape(&f.address),
                f.site.as_ref().map(|s| format!(" htmlUrl=\"{}\"", escape(s))).unwrap_or_default(),
            ));
        }
        out.push_str("    </outline>\n");
    }
    out.push_str("  </body>\n</opml>\n");
    Ok(out)
}

/// One shelf as a list for others to follow (SPEC.md §6.4): what it is
/// called, who keeps it if they care to say, and each feed with its site
/// and a sentence of what it says about itself. Gives the file and how
/// many feeds it names.
pub fn shelf_list(library: &Library, shelf: &str, title: &str, keeper: &str) -> Result<(String, usize)> {
    let shelf = library.shelf(shelf)?;
    let title = if title.trim().is_empty() { shelf.name.as_str() } else { title.trim() };
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<opml version=\"2.0\">\n  <head>\n    <title>{}</title>\n",
        escape(title)
    );
    if !keeper.trim().is_empty() {
        out.push_str(&format!("    <ownerName>{}</ownerName>\n", escape(keeper.trim())));
    }
    out.push_str("  </head>\n  <body>\n");
    let mut count = 0;
    for f in library.feeds()?.iter().filter(|f| f.shelf == shelf.id) {
        let about = f.description.as_deref().map(crate::feed::plain_text).map(|t| sentence(&t)).filter(|t| !t.is_empty());
        out.push_str(&format!(
            "    <outline type=\"rss\" text=\"{0}\" title=\"{0}\" xmlUrl=\"{1}\"{2}{3}/>\n",
            escape(&f.title),
            escape(&f.address),
            f.site.as_ref().map(|s| format!(" htmlUrl=\"{}\"", escape(s))).unwrap_or_default(),
            about.map(|a| format!(" description=\"{}\"", escape(&a))).unwrap_or_default(),
        ));
        count += 1;
    }
    out.push_str("  </body>\n</opml>\n");
    Ok((out, count))
}

/// The first sentence of some words, or their opening if it runs long.
fn sentence(words: &str) -> String {
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let end = words.char_indices().find(|(at, c)| *at >= 30 && matches!(c, '.' | '!' | '?')).map(|(at, c)| at + c.len_utf8());
    match end {
        Some(end) if end <= 200 => words[..end].to_string(),
        _ if words.chars().count() <= 180 => words,
        _ => format!("{}…", words.chars().take(170).collect::<String>().trim_end()),
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
