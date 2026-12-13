//! Subscriptions in and out, as OPML: the list of feeds every reader and
//! player can exchange.

use crate::library::Library;
use crate::{err, Result};
use quick_xml::events::Event;
use quick_xml::Reader;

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

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
