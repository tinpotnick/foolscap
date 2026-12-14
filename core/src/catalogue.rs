//! Asking a catalogue for a name (SPEC.md §6.3). Apple's podcast
//! catalogue and fyyd's: each answers a plain question with no key. One
//! is asked only when the person says so, and told only the words typed.

use crate::{err, Result};

/// Where Apple's catalogue is asked. The words are put on the end.
pub const APPLE: &str = "https://itunes.apple.com/search?media=podcast&entity=podcast&limit=30&term=";

/// Where fyyd's catalogue is asked: an independent podcast directory.
pub const FYYD: &str = "https://api.fyyd.de/0.2/search/podcast?count=30&title=";

/// The catalogues that can be asked, by the short name each goes by.
pub const WHO: [(&str, &str, &str); 2] = [("apple", "Apple", APPLE), ("fyyd", "fyyd", FYYD)];

/// Read what one of them answered.
pub fn read_from(who: &str, text: &str) -> Result<Vec<Answer>> {
    match who {
        "apple" => read(text),
        "fyyd" => read_fyyd(text),
        _ => err("that is not a catalogue this app can ask"),
    }
}

/// Read what fyyd answered.
pub fn read_fyyd(text: &str) -> Result<Vec<Answer>> {
    let Ok(answer) = serde_json::from_str::<serde_json::Value>(text) else {
        return err("the catalogue's answer could not be read");
    };
    let Some(results) = answer["data"].as_array() else {
        return err("the catalogue's answer could not be read");
    };
    let words = |v: &serde_json::Value| v.as_str().map(str::trim).filter(|w| !w.is_empty() && *w != "None").map(str::to_string);
    let web = |a: &String| a.starts_with("https://") || a.starts_with("http://");
    let mut found: Vec<Answer> = Vec::new();
    for r in results {
        let (Some(title), Some(address)) = (words(&r["title"]), words(&r["xmlURL"]).filter(web)) else { continue };
        if found.iter().any(|f| f.address == address) {
            continue;
        }
        found.push(Answer {
            title,
            by: words(&r["author"]),
            address,
            picture: words(&r["thumbImageURL"]).or(words(&r["imgURL"])).filter(web),
            subject: None,
        });
    }
    Ok(found)
}

/// One thing a catalogue answered with.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    pub title: String,
    /// Who makes it, as the catalogue has it.
    pub by: Option<String>,
    /// Its feed.
    pub address: String,
    pub picture: Option<String>,
    /// The subject the catalogue files it under.
    pub subject: Option<String>,
}

/// The address to fetch to ask for these words.
pub fn question(base: &str, words: &str) -> String {
    let asked: String = url::form_urlencoded::byte_serialize(words.trim().as_bytes()).collect();
    format!("{base}{asked}")
}

/// Read what Apple answered. Anything without a feed of its own on the
/// web is left out: it could not be followed.
pub fn read(text: &str) -> Result<Vec<Answer>> {
    let Ok(answer) = serde_json::from_str::<serde_json::Value>(text) else {
        return err("the catalogue's answer could not be read");
    };
    let Some(results) = answer["results"].as_array() else {
        return err("the catalogue's answer could not be read");
    };
    let words = |v: &serde_json::Value| v.as_str().map(str::trim).filter(|w| !w.is_empty()).map(str::to_string);
    let web = |a: String| a.starts_with("https://") || a.starts_with("http://");
    let mut found: Vec<Answer> = Vec::new();
    for r in results {
        let (Some(title), Some(address)) = (words(&r["collectionName"]), words(&r["feedUrl"]).filter(|a| web(a.clone()))) else { continue };
        if found.iter().any(|f| f.address == address) {
            continue;
        }
        found.push(Answer {
            title,
            by: words(&r["artistName"]),
            address,
            picture: words(&r["artworkUrl100"]).or(words(&r["artworkUrl60"])).filter(|a| web(a.clone())),
            subject: words(&r["primaryGenreName"]),
        });
    }
    Ok(found)
}
