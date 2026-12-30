//! Fetching. The only part of the core that touches the network.

use crate::feed::{self, Parsed};
use crate::library::Library;
use crate::{err, Result};
use std::io::Read;
use std::time::Duration;

/// Feeds larger than this are refused.
const LIMIT: u64 = 30 * 1024 * 1024;

pub struct Page {
    pub body: Vec<u8>,
    pub etag: Option<String>,
    pub modified: Option<String>,
}

/// How many times an address may send us on to another before we give
/// up. A podcast's audio often passes through one counting service after
/// another on its way to the file: six were met in use, which was one
/// more than the five allowed by default. Browsers allow twenty.
const REDIRECTS: u32 = 20;

/// Fetch an address. `None` means the server says it has not changed since
/// the `etag` and `modified` it was shown.
pub fn get(address: &str, etag: Option<&str>, modified: Option<&str>) -> Result<Option<Page>> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout(Duration::from_secs(60))
        .user_agent(concat!("Foolscap/", env!("CARGO_PKG_VERSION")))
        .redirects(REDIRECTS)
        .build();
    let mut request = agent.get(address);
    if let Some(e) = etag {
        request = request.set("If-None-Match", e);
    }
    if let Some(m) = modified {
        request = request.set("If-Modified-Since", m);
    }
    let response = match request.call() {
        Ok(r) => r,
        Err(ureq::Error::Status(code, _)) => {
            return err(match code {
                404 | 410 => "nothing is at that address any more".to_string(),
                401 | 403 => "the site refused to hand that over".to_string(),
                c => format!("the site answered with an error ({c})"),
            })
        }
        Err(e) => return err(format!("could not reach the site ({e})")),
    };
    if response.status() == 304 {
        return Ok(None);
    }
    let etag = response.header("ETag").map(str::to_string);
    let modified = response.header("Last-Modified").map(str::to_string);
    let mut body = Vec::new();
    response
        .into_reader()
        .take(LIMIT + 1)
        .read_to_end(&mut body)
        .or_else(|e| err(format!("the connection dropped part way ({e})")))?;
    if body.len() as u64 > LIMIT {
        return err("that is too large to be a feed");
    }
    Ok(Some(Page { body, etag, modified }))
}

/// Ask a catalogue for a name. `base` is where it is asked.
pub fn ask(who: &str, base: &str, words: &str) -> Result<Vec<crate::catalogue::Answer>> {
    match get(&crate::catalogue::question(base, words), None, None)? {
        Some(page) => crate::catalogue::read_from(who, &String::from_utf8_lossy(&page.body)),
        None => err("the catalogue gave no answer"),
    }
}

/// Fetch the list at an address.
pub fn list(address: &str) -> Result<crate::opml::ListFile> {
    let Some(page) = get(address.trim(), None, None)? else {
        return err("the site sent nothing back");
    };
    crate::opml::read_list(&String::from_utf8_lossy(&page.body), address.trim())
}

/// Find the feed at or behind an address: the address may be a feed itself
/// or a site's page that names its feed.
pub fn find(address: &str) -> Result<(String, Parsed, Page)> {
    let address = complete(address)?;
    let Some(page) = get(&address, None, None)? else {
        return err("the site sent nothing");
    };
    if let Ok(parsed) = feed::parse(&page.body, &address) {
        return Ok((address, parsed, page));
    }
    let html = String::from_utf8_lossy(&page.body);
    let Some(found) = feed::find_feeds(&html, &address).into_iter().next() else {
        // The page does not say. Many sites have one all the same, in one
        // of a few usual places.
        for place in feed::usual_places(&address) {
            if let Ok(Some(page)) = get(&place, None, None) {
                if let Ok(parsed) = feed::parse(&page.body, &place) {
                    return Ok((place, parsed, page));
                }
            }
        }
        return err("no feed was found at that address");
    };
    let Some(page) = get(&found, None, None)? else {
        return err("the site sent nothing");
    };
    let parsed = feed::parse(&page.body, &found)?;
    Ok((found, parsed, page))
}

/// Follow the feed at or behind an address, and fetch it. Returns the
/// feed's id.
pub fn subscribe(library: &mut Library, address: &str, shelf: &str) -> Result<String> {
    let (address, parsed, page) = find(address)?;
    let id = library.subscribe(&address, shelf)?;
    library.store_fetched(&id, &parsed, page.etag.as_deref(), page.modified.as_deref())?;
    fetch_cover(library, &id)?;
    Ok(id)
}

/// Fetch a feed's address and read it. `None` means the server says it has
/// not changed. Touches no library, so it can run while the library is free
/// for other work.
pub fn fetch(address: &str, etag: Option<&str>, modified: Option<&str>) -> Result<Option<(Parsed, Page)>> {
    match get(address, etag, modified)? {
        None => Ok(None),
        Some(page) => feed::parse(&page.body, address).map(|parsed| Some((parsed, page))),
    }
}

/// Keep what `fetch` brought, or note why it failed against the feed so it
/// can be shown beside it. Returns how many entries are new.
pub fn keep(library: &mut Library, feed_id: &str, outcome: Result<Option<(Parsed, Page)>>) -> Result<usize> {
    match outcome {
        Ok(None) => {
            library.note_fetched(feed_id, None)?;
            Ok(0)
        }
        Ok(Some((parsed, page))) => {
            library.store_fetched(feed_id, &parsed, page.etag.as_deref(), page.modified.as_deref())
        }
        Err(e) => {
            library.note_fetched(feed_id, Some(&e.0))?;
            Err(e)
        }
    }
}

/// Fetch one feed again. Returns how many entries are new.
pub fn refresh(library: &mut Library, feed_id: &str) -> Result<usize> {
    let (address, etag, modified) = library.fetch_details(feed_id)?;
    let outcome = fetch(&address, etag.as_deref(), modified.as_deref());
    let new = keep(library, feed_id, outcome)?;
    fetch_cover(library, feed_id)?;
    Ok(new)
}

/// Fetch a feed's cover if it has none, or the feed now names another.
pub fn fetch_cover(library: &mut Library, feed_id: &str) -> Result<()> {
    if let Some(wanted) = library.cover_wanted(feed_id)? {
        let found = cover(wanted.image.as_deref(), wanted.site.as_deref(), &wanted.address);
        library.store_cover(feed_id, wanted.image.as_deref(), found.as_ref().map(|(p, _)| p.as_slice()))?;
    }
    Ok(())
}

/// Whether a fetch failed because the site could not be reached at all,
/// as with no connection, and not because of what the site answered.
pub fn unreachable(error: &crate::Error) -> bool {
    error.0.starts_with("could not reach the site") || error.0.starts_with("the connection dropped")
}

/// Fetch an article's own page and pick the article out of it.
pub fn whole(link: &str) -> Result<String> {
    let Some(page) = get(link, None, None)? else {
        return err("the site sent nothing");
    };
    match crate::article::whole(&String::from_utf8_lossy(&page.body), link) {
        Some(article) => Ok(article),
        None => err("no article could be picked out of the site's page; it may want signing in to, or be drawn by scripts"),
    }
}

/// Episodes larger than this are refused.
const AUDIO_LIMIT: u64 = 4 * 1024 * 1024 * 1024;

/// Download an address into a file, saying as it goes how much has come
/// and how much is expected. `progress` answers whether to carry on; if it
/// says no, or anything fails, the part-made file is removed. Gives the
/// file's size.
pub fn download(
    address: &str,
    file: &std::path::Path,
    progress: &mut dyn FnMut(u64, Option<u64>) -> bool,
) -> Result<u64> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .user_agent(concat!("Foolscap/", env!("CARGO_PKG_VERSION")))
        .redirects(REDIRECTS)
        .build();
    let response = match agent.get(address).call() {
        Ok(r) => r,
        Err(ureq::Error::Status(code, _)) => {
            return err(match code {
                404 | 410 => "nothing is at that address any more".to_string(),
                401 | 403 => "the site refused to hand that over".to_string(),
                c => format!("the site answered with an error ({c})"),
            })
        }
        Err(e) => return err(format!("could not reach the site ({e})")),
    };
    // A web page is not something to play, whatever the feed called it.
    let kind = response.header("Content-Type").unwrap_or("").trim().to_ascii_lowercase();
    if kind.starts_with("text/html") || kind.starts_with("application/xhtml") {
        return err("that address gave a web page, not something to play");
    }
    let expected = response.header("Content-Length").and_then(|l| l.parse::<u64>().ok());
    let part = file.with_extension("part");
    let outcome = (|| {
        let mut out = std::fs::File::create(&part).or_else(|e| err(format!("could not write the file ({e})")))?;
        let mut reader = response.into_reader();
        let mut buffer = vec![0u8; 256 * 1024];
        let mut got = 0u64;
        loop {
            let n = reader.read(&mut buffer).or_else(|e| err(format!("the connection dropped part way ({e})")))?;
            if n == 0 {
                break;
            }
            std::io::Write::write_all(&mut out, &buffer[..n]).or_else(|e| err(format!("could not write the file ({e})")))?;
            got += n as u64;
            if got > AUDIO_LIMIT {
                return err("that is too large to keep");
            }
            if !progress(got, expected) {
                return err("stopped");
            }
        }
        if expected.is_some_and(|e| got < e) {
            return err("the connection dropped part way");
        }
        if got == 0 {
            return err("the site sent nothing");
        }
        std::fs::rename(&part, file).or_else(|e| err(format!("could not write the file ({e})")))?;
        Ok(got)
    })();
    if outcome.is_err() {
        let _ = std::fs::remove_file(&part);
    }
    outcome
}

/// Covers are kept small: enough for a list and for the player.
const COVER_SIZE: u32 = 256;

/// A picture made small enough to keep, as a PNG. `None` if it is not a
/// picture this app can read.
pub fn shrink(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    // A picture can claim to be enormous; do not take its word for it.
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(10_000);
    limits.max_image_height = Some(10_000);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let picture = reader.decode().ok()?;
    if picture.width() == 0 || picture.height() == 0 {
        return None;
    }
    let small = if picture.width() > COVER_SIZE || picture.height() > COVER_SIZE {
        picture.resize(COVER_SIZE, COVER_SIZE, image::imageops::FilterType::Triangle)
    } else {
        picture
    };
    let mut out = Vec::new();
    small.to_rgba8().write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png).ok()?;
    Some(out)
}

/// Fetch a feed's cover: the picture the feed names, else the icon of its
/// site. Gives the picture, shrunk, and where it came from. Fetched once
/// and kept, so looking at it later asks nobody for anything.
pub fn cover(image: Option<&str>, site: Option<&str>, feed_address: &str) -> Option<(Vec<u8>, String)> {
    let picture = |address: &str| {
        let page = get(address, None, None).ok()??;
        shrink(&page.body).map(|small| (small, address.to_string()))
    };
    if let Some(found) = image.and_then(picture) {
        return Some(found);
    }
    let home = site
        .and_then(|s| url::Url::parse(s).ok())
        .or_else(|| url::Url::parse(feed_address).ok()?.join("/").ok())
        .filter(|u| u.scheme() == "http" || u.scheme() == "https")?;
    let mut candidates = match get(home.as_str(), None, None) {
        Ok(Some(page)) => feed::find_icons(&String::from_utf8_lossy(&page.body), home.as_str()),
        _ => Vec::new(),
    };
    candidates.extend(home.join("/favicon.ico").ok().map(|u| u.to_string()));
    candidates.iter().take(4).find_map(|c| picture(c))
}

/// An address as typed, made whole: "example.com" becomes
/// "https://example.com/".
fn complete(address: &str) -> Result<String> {
    let address = address.trim();
    let with_scheme = if address.contains("://") {
        address.to_string()
    } else {
        format!("https://{address}")
    };
    match url::Url::parse(&with_scheme) {
        Ok(u) if u.scheme() == "http" || u.scheme() == "https" => Ok(u.to_string()),
        _ => err("that does not look like a web address"),
    }
}
