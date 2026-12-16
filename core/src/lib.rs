//! Foolscap core. No interface and nothing particular to one platform.
//!
//! - `store`: what is yours, kept as numbered changes (SPEC.md §7.2).
//! - `library`: feeds, shelves and entries as the interface sees them.
//! - `feed`: reading a feed, and finding one from a site's address.
//! - `net`: fetching. The only part that touches the network.
//! - `opml`: subscriptions in and out, and reading a list.
//! - `sync`: two devices meeting and swapping what each lacks (SPEC.md §8).
//! - `backup`: everything that is yours as one file (SPEC.md §8.6).
//! - `lists`: lists of feeds that are followed (SPEC.md §6.1).

pub mod article;
pub mod backup;
pub mod cut;
pub mod feed;
pub mod library;
pub mod catalogue;
pub mod lists;
pub mod net;
pub mod opml;
pub mod store;
pub mod sync;

pub use library::{Entry, Feed, Library, Shelf};
pub use store::{Body, Op, Store};

/// One error type, carrying words fit to show a person.
#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error(format!("the store could not be read or written: {e}"))
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error(format!("stored data was not in the expected form: {e}"))
    }
}

pub type Result<T> = std::result::Result<T, Error>;

pub(crate) fn err<T>(message: impl Into<String>) -> Result<T> {
    Err(Error(message.into()))
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The first 16 hex digits of the SHA-256 of the parts, joined by newlines.
pub(crate) fn short_hash(parts: &[&str]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    for (i, p) in parts.iter().enumerate() {
        if i > 0 {
            h.update(b"\n");
        }
        h.update(p.as_bytes());
    }
    hex(&h.finalize()[..8])
}

pub fn random_id() -> String {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("the system gave no random bytes");
    hex(&b)
}
