//! Asking a catalogue for a name (SPEC.md §6.3). Only Apple's podcast
//! catalogue for now: it answers a plain question with no key. It is
//! asked only when the person says so, and told only the words typed.

use crate::{err, Result};

/// Where Apple's catalogue is asked. The words are put on the end.
pub const APPLE: &str = "https://itunes.apple.com/search?media=podcast&entity=podcast&limit=30&term=";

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
