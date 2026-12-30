//! Reading a feed, and finding one from a site's address. No network here.

use crate::{err, Result};

/// A feed as fetched: a podcast, a blog, or both at once.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Parsed {
    pub title: String,
    pub site: Option<String>,
    pub description: Option<String>,
    /// Who makes it, where the feed says.
    pub author: Option<String>,
    /// The address of its cover or icon, where the feed names one.
    pub image: Option<String>,
    pub entries: Vec<ParsedEntry>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParsedEntry {
    /// The entry's own id from the feed. Where a feed gives none, one is
    /// made from the entry's link and title, so it holds as long as those do.
    pub id: String,
    pub title: String,
    /// Seconds since 1970.
    pub published: Option<i64>,
    pub link: Option<String>,
    pub summary: Option<String>,
    pub content: Option<String>,
    pub audio: Option<Audio>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Audio {
    pub address: String,
    pub kind: Option<String>,
    pub bytes: Option<i64>,
    pub seconds: Option<i64>,
}

const AUDIO_ENDINGS: [&str; 7] = [".mp3", ".m4a", ".ogg", ".opus", ".aac", ".wav", ".flac"];

/// Read RSS, Atom or JSON Feed. `address` is where it came from, used to
/// complete addresses given relative to it.
pub fn parse(bytes: &[u8], address: &str) -> Result<Parsed> {
    let feed = feed_rs::parser::Builder::new()
        .base_uri(Some(address))
        .build()
        .parse(mend_lengths(&drop_players(bytes)).as_slice())
        .or_else(|e| err(format!("that is not a feed this app can read ({e})")))?;

    let entries = feed
        .entries
        .into_iter()
        .map(|e| {
            let audio = e.media.iter().find_map(|m| {
                m.content.iter().find_map(|c| {
                    let address = c.url.as_ref()?.to_string();
                    let kind = c.content_type.as_ref().map(|t| t.to_string());
                    let path = address.split(['?', '#']).next().unwrap_or("").to_lowercase();
                    let is_audio = kind.as_deref().is_some_and(|k| k.starts_with("audio/"))
                        || AUDIO_ENDINGS.iter().any(|x| path.ends_with(x));
                    is_audio.then(|| Audio {
                        address,
                        kind,
                        bytes: c.size.map(|s| s as i64).filter(|s| *s > 0),
                        seconds: c.duration.or(m.duration).map(|d| d.as_secs() as i64),
                    })
                })
            });
            let link = e
                .links
                .iter()
                .find(|l| matches!(l.rel.as_deref(), None | Some("alternate")))
                .or(e.links.first())
                .map(|l| l.href.clone());
            let title = e.title.map(|t| t.content.trim().to_string()).unwrap_or_default();
            ParsedEntry {
                id: e.id,
                title: if title.is_empty() { "(no title)".into() } else { title },
                published: e.published.or(e.updated).map(|d| d.timestamp()),
                link,
                summary: e.summary.map(|t| t.content),
                content: e.content.and_then(|c| c.body),
                audio,
            }
        })
        .collect();

    Ok(Parsed {
        title: feed.title.map(|t| t.content.trim().to_string()).unwrap_or_default(),
        site: feed
            .links
            .iter()
            .find(|l| l.rel.as_deref() != Some("self"))
            .map(|l| l.href.clone()),
        description: feed.description.map(|t| t.content),
        author: Some(feed.authors.iter().map(|a| a.name.trim()).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", "))
            .filter(|a| !a.is_empty()),
        image: feed.logo.or(feed.icon).map(|i| i.uri),
        entries,
    })
}

/// Some feeds name, inside an episode's sound, a web page that plays it
/// (`<media:player>`), and the feed reader underneath then gives the
/// page's address as the sound's. Found in use: a podcast that would not
/// play, each episode "downloaded" as a web page. A page is never what
/// this app plays, so the players are taken out before the feed is read.
fn drop_players(bytes: &[u8]) -> Vec<u8> {
    const OPEN: &[u8] = b"<media:player";
    const CLOSE: &[u8] = b"</media:player>";
    let find = |hay: &[u8], needle: &[u8]| hay.windows(needle.len()).position(|w| w == needle);
    let mut out = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    while let Some(at) = find(rest, OPEN) {
        // Only the element itself, not one whose name merely begins so.
        let named = rest.get(at + OPEN.len()).is_some_and(|b| b.is_ascii_whitespace() || *b == b'>' || *b == b'/');
        let Some(end) = rest[at..].iter().position(|b| *b == b'>').filter(|_| named) else {
            out.extend_from_slice(&rest[..at + OPEN.len()]);
            rest = &rest[at + OPEN.len()..];
            continue;
        };
        out.extend_from_slice(&rest[..at]);
        let after = &rest[at + end + 1..];
        // Closed in its own tag, or further on.
        let alone = rest[at + end - 1] == b'/';
        rest = match find(after, CLOSE).filter(|_| !alone) {
            Some(close) => &after[close + CLOSE.len()..],
            None => after,
        };
    }
    out.extend_from_slice(rest);
    out
}

/// Episode lengths written as minutes and seconds ("10:05") are common,
/// and the feed reader underneath takes them for ten seconds. Rewrite them
/// as hours, minutes and seconds ("0:10:05"), which it reads correctly.
fn mend_lengths(bytes: &[u8]) -> Vec<u8> {
    const OPEN: &[u8] = b":duration>";
    let mut out = Vec::with_capacity(bytes.len() + 64);
    let mut rest = bytes;
    while let Some(at) = rest.windows(OPEN.len()).position(|w| w == OPEN) {
        let text_start = at + OPEN.len();
        out.extend_from_slice(&rest[..text_start]);
        rest = &rest[text_start..];
        let text_end = rest.iter().position(|b| *b == b'<').unwrap_or(rest.len());
        let text = std::str::from_utf8(&rest[..text_end]).unwrap_or("").trim();
        let parts: Vec<&str> = text.split(':').collect();
        let digits = |p: &&str| !p.is_empty() && p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit());
        if parts.len() == 2 && parts.iter().all(digits) {
            out.extend_from_slice(format!("0:{:0>2}:{:0>2}", parts[0], parts[1]).as_bytes());
            rest = &rest[text_end..];
        }
    }
    out.extend_from_slice(rest);
    out
}

/// Where a site's feed usually is, for a site whose page does not say:
/// beside the page that was given, then at the top of the site.
pub fn usual_places(page_address: &str) -> Vec<String> {
    const NAMES: [&str; 7] = ["feed/", "feed", "rss", "rss.xml", "atom.xml", "feed.xml", "index.xml"];
    let Ok(page) = url::Url::parse(page_address) else { return Vec::new() };
    let mut beside = page.clone();
    beside.set_query(None);
    beside.set_fragment(None);
    if !beside.path().ends_with('/') {
        beside.set_path(&format!("{}/", beside.path()));
    }
    let mut out: Vec<String> = Vec::new();
    for base in [Some(beside), page.join("/").ok()].into_iter().flatten() {
        for name in NAMES {
            if let Ok(place) = base.join(name) {
                let place = place.to_string();
                if !out.contains(&place) {
                    out.push(place);
                }
            }
        }
    }
    out
}

/// The icons a web page says it has, best first: the large one made for a
/// phone's home screen, then the others by size. Pictures drawn as SVG are
/// left out, since they cannot be shrunk and kept here.
pub fn find_icons(html: &str, page_address: &str) -> Vec<String> {
    let base = url::Url::parse(page_address).ok();
    let mut found: Vec<(u32, String)> = Vec::new();
    for tag in tags(html, "link") {
        let rel = attribute(&tag, "rel").unwrap_or_default().to_lowercase();
        if !rel.split_whitespace().any(|r| r == "icon" || r.starts_with("apple-touch-icon")) {
            continue;
        }
        let Some(href) = attribute(&tag, "href").map(|h| h.replace("&amp;", "&").trim().to_string()) else { continue };
        let kind = attribute(&tag, "type").unwrap_or_default().to_lowercase();
        if kind.contains("svg") || href.split(['?', '#']).next().unwrap_or("").to_lowercase().ends_with(".svg") {
            continue;
        }
        let Some(address) = base.as_ref().and_then(|b| b.join(&href).ok()).or_else(|| url::Url::parse(&href).ok())
        else {
            continue;
        };
        if address.scheme() != "http" && address.scheme() != "https" {
            continue;
        }
        let size = attribute(&tag, "sizes")
            .and_then(|s| s.split(['x', 'X']).next().and_then(|n| n.trim().parse::<u32>().ok()))
            .unwrap_or(if rel.contains("apple-touch-icon") { 180 } else { 16 });
        found.push((size, address.to_string()));
    }
    found.sort_by_key(|a| std::cmp::Reverse(a.0));
    found.into_iter().map(|(_, address)| address).collect()
}

/// Each opening tag of one name in a page, as written.
fn tags(html: &str, name: &str) -> Vec<String> {
    // Lower case letter by letter, so places in one are places in the other.
    let lower = html.to_ascii_lowercase();
    let open = format!("<{name}");
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(found) = lower[at..].find(&open) {
        let start = at + found;
        let after = lower[start + open.len()..].chars().next();
        let end = lower[start..].find('>').map_or(lower.len(), |e| start + e);
        if after.is_some_and(|c| c.is_whitespace() || c == '/') {
            out.push(html[start..end].to_string());
        }
        at = end.max(start + open.len());
    }
    out
}

/// The feeds a web page says it has, in the order it lists them.
pub fn find_feeds(html: &str, page_address: &str) -> Vec<String> {
    let base = url::Url::parse(page_address).ok();
    let lower = html.to_ascii_lowercase();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = lower[from..].find("<link") {
        let start = from + at;
        let end = lower[start..].find('>').map_or(html.len(), |e| start + e);
        let tag = &html[start..end];
        from = end;
        let rel = attribute(tag, "rel").unwrap_or_default().to_ascii_lowercase();
        let kind = attribute(tag, "type").unwrap_or_default().to_ascii_lowercase();
        let is_feed = rel.split_whitespace().any(|r| r == "alternate")
            && (kind.contains("rss") || kind.contains("atom") || kind.contains("feed+json"));
        if !is_feed {
            continue;
        }
        if let Some(href) = attribute(tag, "href") {
            let href = href.replace("&amp;", "&");
            let full = match &base {
                Some(b) => b.join(&href).map(|u| u.to_string()).ok(),
                None => Some(href),
            };
            if let Some(f) = full {
                if !out.contains(&f) {
                    out.push(f);
                }
            }
        }
    }
    out
}

/// The value of one attribute in an HTML tag.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(name) {
        let start = from + at;
        from = start + name.len();
        // A whole attribute name, not the tail of another.
        let before = lower[..start].chars().next_back();
        if !before.is_some_and(|c| c.is_whitespace() || c == '"' || c == '\'') {
            continue;
        }
        let rest = tag[from..].trim_start();
        let Some(rest) = rest.strip_prefix('=') else { continue };
        let rest = rest.trim_start();
        return Some(match rest.chars().next() {
            Some(q @ ('"' | '\'')) => rest[1..].split(q).next().unwrap_or("").to_string(),
            _ => rest.split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or("").to_string(),
        });
    }
    None
}

/// HTML as plain words, for a terminal or a one-line summary. Crude: tags
/// go, paragraphs become line breaks, the commonest entities are read.
pub fn plain_text(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let after = &rest[open..];
        let close = after.find('>').map_or(after.len(), |c| c + 1);
        let tag = after[..close].to_ascii_lowercase();
        if ["<p", "</p", "<br", "<li", "</h", "<div", "</div"].iter().any(|t| tag.starts_with(t)) {
            out.push('\n');
        }
        rest = &after[close..];
    }
    out.push_str(rest);
    let out = out
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'");
    // Tidy the spacing: no runs of spaces, at most one blank line.
    let mut tidy = String::new();
    let mut blank = 0;
    for line in out.lines() {
        let line = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if line.is_empty() {
            blank += 1;
            continue;
        }
        if !tidy.is_empty() {
            tidy.push_str(if blank > 0 { "\n\n" } else { "\n" });
        }
        blank = 0;
        tidy.push_str(&line);
    }
    tidy
}
