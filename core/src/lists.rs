//! Lists: sets of feeds someone chose, kept as OPML at an address, and
//! followed instead of copied (SPEC.md §6.1). That a list is followed is
//! yours and goes through the store. What the list held when it was last
//! fetched is kept beside it, on this device only.

use crate::library::Library;
use crate::opml::ListFile;
use crate::{err, short_hash, Result};
use rusqlite::{params, OptionalExtension};
use serde_json::Value;

pub(crate) const CACHE: &str = "
CREATE TABLE IF NOT EXISTS fetched_list (
    id TEXT PRIMARY KEY, address TEXT NOT NULL, title TEXT, keeper TEXT,
    first INTEGER, fetched INTEGER, problem TEXT, more INTEGER NOT NULL DEFAULT 0,
    reached INTEGER
);
CREATE TABLE IF NOT EXISTS fetched_list_item (
    list TEXT NOT NULL, address TEXT NOT NULL, title TEXT NOT NULL,
    site TEXT, about TEXT, is_list INTEGER NOT NULL, under TEXT,
    place INTEGER NOT NULL, first_seen INTEGER NOT NULL, gone INTEGER,
    PRIMARY KEY (list, address)
);
CREATE TABLE IF NOT EXISTS fetched_art (
    id TEXT PRIMARY KEY, picture BLOB, fetched INTEGER NOT NULL
);
";

/// A list as it is known here.
#[derive(Debug, Clone)]
pub struct List {
    pub id: String,
    pub address: String,
    pub title: String,
    pub keeper: Option<String>,
    /// When it was last fetched, if it ever was.
    pub fetched: Option<i64>,
    /// Why the last try failed, if it did.
    pub problem: Option<String>,
    pub followed: bool,
    /// How many things it names now.
    pub count: usize,
    /// How many were added since it was last looked at. Only counted
    /// for a list that is followed.
    pub new: usize,
    /// How many it named beyond what is kept.
    pub more: usize,
}

/// One thing a list names: a feed, or another list.
#[derive(Debug, Clone)]
pub struct Named {
    pub title: String,
    pub address: String,
    pub site: Option<String>,
    pub about: Option<String>,
    /// Where a picture of it is kept, if the list says.
    pub picture: Option<String>,
    pub is_list: bool,
    /// The heading it sits under in the list, if the list has headings.
    pub under: Option<String>,
    /// Added since the list was last looked at.
    pub new: bool,
    /// The keeper has since dropped it.
    pub gone: bool,
}

/// Something found by name in the lists kept here.
#[derive(Debug, Clone)]
pub struct Found {
    pub named: Named,
    pub list: String,
    pub list_title: String,
}

impl Library {
    /// The picture kept for something a list or a catalogue named, by
    /// the id its feed would have. `Some(None)` means it was looked for
    /// and there was none, so nobody need be asked again today.
    pub fn art(&self, id: &str, now: i64) -> Result<Option<Option<Vec<u8>>>> {
        // That there was none is believed for a day: it may only have
        // been out of reach.
        Ok(self
            .store()
            .db
            .query_row(
                "SELECT picture FROM fetched_art WHERE id = ?1 AND (picture IS NOT NULL OR fetched > ?2)",
                params![id, now - 86_400],
                |r| r.get(0),
            )
            .optional()?)
    }

    pub fn store_art(&mut self, id: &str, picture: Option<&[u8]>, at: i64) -> Result<()> {
        self.store().db.execute(
            "INSERT INTO fetched_art (id, picture, fetched) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET picture = excluded.picture, fetched = excluded.fetched",
            params![id, picture, at],
        )?;
        Ok(())
    }

    pub fn list_id(address: &str) -> String {
        short_hash(&["list", address.trim()])
    }

    /// Follow the list at an address. Nothing in it is followed by this.
    pub fn follow_list(&mut self, address: &str) -> Result<String> {
        let address = address.trim();
        if !(address.starts_with("http://") || address.starts_with("https://")) {
            return err("a list is followed by its address, which starts with http");
        }
        let id = Library::list_id(address);
        let thing = format!("list/{id}");
        self.store_mut().set(&thing, "address", Value::String(address.to_string()))?;
        self.store_mut().set(&thing, "deleted", Value::Bool(false))?;
        Ok(id)
    }

    /// Stop following a list. The feeds followed from it stay followed.
    pub fn unfollow_list(&mut self, id: &str) -> Result<()> {
        self.store_mut().set(&format!("list/{id}"), "deleted", Value::Bool(true))
    }

    /// The address of a list that is followed.
    fn followed_address(&self, id: &str) -> Result<Option<String>> {
        let thing = format!("list/{id}");
        if self.store().get(&thing, "deleted")? == Some(Value::Bool(true)) {
            return Ok(None);
        }
        Ok(self.store().get(&thing, "address")?.and_then(|v| v.as_str().map(str::to_string)))
    }

    fn looked(&self, id: &str) -> Result<i64> {
        Ok(self.store().get(&format!("list/{id}"), "looked")?.and_then(|v| v.as_i64()).unwrap_or(0))
    }

    /// Say that a followed list has been looked at, so that what it held
    /// then is no longer shown as added.
    pub fn list_looked(&mut self, id: &str, at: i64) -> Result<()> {
        if self.followed_address(id)?.is_some() {
            self.store_mut().set(&format!("list/{id}"), "looked", Value::from(at))?;
        }
        Ok(())
    }

    /// Keep what a fetch of a list brought. What it no longer names is
    /// marked as dropped, not forgotten.
    pub fn store_list(&mut self, address: &str, file: &ListFile, at: i64) -> Result<String> {
        let id = Library::list_id(address);
        let tx = self.store_mut().db.transaction()?;
        tx.execute(
            "INSERT INTO fetched_list (id, address, title, keeper, first, fetched, problem, more)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5, NULL, ?6)
             ON CONFLICT (id) DO UPDATE SET title = excluded.title, keeper = excluded.keeper,
               first = COALESCE(first, excluded.first), fetched = excluded.fetched, problem = NULL, more = excluded.more",
            params![id, address.trim(), file.title, file.keeper, at, file.more as i64],
        )?;
        tx.execute("UPDATE fetched_list_item SET gone = COALESCE(gone, ?2), place = -1 WHERE list = ?1", params![id, at])?;
        for (place, item) in file.items.iter().enumerate() {
            tx.execute(
                "INSERT INTO fetched_list_item (list, address, title, site, about, is_list, under, place, first_seen, gone, picture)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL, ?10)
                 ON CONFLICT (list, address) DO UPDATE SET title = excluded.title, site = excluded.site,
                   about = excluded.about, is_list = excluded.is_list, under = excluded.under,
                   place = excluded.place, gone = NULL, picture = excluded.picture",
                params![id, item.address, item.title, item.site, item.about, item.list, item.under, place as i64, at, item.picture],
            )?;
        }
        tx.commit()?;
        Ok(id)
    }

    /// Note that a list could not be fetched. What was kept stays.
    /// Note that a list came from its own address just now, and not
    /// from a copy that came with the app.
    pub fn note_list_reached(&mut self, address: &str, at: i64) -> Result<()> {
        self.store().db.execute("UPDATE fetched_list SET reached = ?2 WHERE id = ?1", params![Library::list_id(address), at])?;
        Ok(())
    }

    /// Whether a list has ever come from its own address.
    pub fn list_reached(&self, id: &str) -> Result<bool> {
        let at: Option<Option<i64>> =
            self.store().db.query_row("SELECT reached FROM fetched_list WHERE id = ?1", params![id], |r| r.get(0)).optional()?;
        Ok(at.flatten().is_some())
    }

    pub fn note_list_problem(&mut self, address: &str, problem: &str) -> Result<()> {
        self.store().db.execute(
            "INSERT INTO fetched_list (id, address, problem) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET problem = excluded.problem",
            params![Library::list_id(address), address.trim(), problem],
        )?;
        Ok(())
    }

    /// A list by its id: one that is followed, or one that was opened and
    /// is still kept.
    pub fn list(&self, id: &str) -> Result<Option<List>> {
        let followed = self.followed_address(id)?;
        let kept = self
            .store()
            .db
            .query_row(
                "SELECT address, title, keeper, fetched, problem, more, first FROM fetched_list WHERE id = ?1",
                params![id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, Option<String>>(1)?,
                        r.get::<_, Option<String>>(2)?,
                        r.get::<_, Option<i64>>(3)?,
                        r.get::<_, Option<String>>(4)?,
                        r.get::<_, i64>(5)?,
                        r.get::<_, Option<i64>>(6)?,
                    ))
                },
            )
            .optional()?;
        let Some(address) = followed.clone().or_else(|| kept.as_ref().map(|k| k.0.clone())) else {
            return Ok(None);
        };
        let (title, keeper, fetched, problem, more, first) = match kept {
            Some((_, title, keeper, fetched, problem, more, first)) => (title, keeper, fetched, problem, more, first),
            None => (None, None, None, None, 0, None),
        };
        let since = first.unwrap_or(i64::MAX).max(self.looked(id)?);
        let (count, new): (i64, i64) = self.store().db.query_row(
            "SELECT COUNT(*), COALESCE(SUM(first_seen > ?2), 0) FROM fetched_list_item WHERE list = ?1 AND gone IS NULL",
            params![id, since],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        Ok(Some(List {
            id: id.to_string(),
            title: title.filter(|t| !t.trim().is_empty()).unwrap_or_else(|| address.clone()),
            address,
            keeper,
            fetched,
            problem,
            followed: followed.is_some(),
            count: count as usize,
            new: if followed.is_some() { new as usize } else { 0 },
            more: more as usize,
        }))
    }

    /// The lists that are followed, by name.
    pub fn followed_lists(&self) -> Result<Vec<List>> {
        let mut out = Vec::new();
        for thing in self.store().things("list/")?.keys() {
            if let Some(list) = self.list(thing.trim_start_matches("list/"))? {
                if list.followed {
                    out.push(list);
                }
            }
        }
        out.sort_by_key(|l| l.title.to_lowercase());
        Ok(out)
    }

    /// What a list names, in the keeper's order, with what was dropped
    /// since at the end.
    pub fn list_names(&self, id: &str) -> Result<Vec<Named>> {
        let Some(list) = self.list(id)? else { return Ok(Vec::new()) };
        let first: Option<i64> =
            self.store().db.query_row("SELECT first FROM fetched_list WHERE id = ?1", params![id], |r| r.get(0)).optional()?.flatten();
        let since = if list.followed { first.unwrap_or(i64::MAX).max(self.looked(id)?) } else { i64::MAX };
        let mut q = self.store().db.prepare(
            "SELECT title, address, site, about, is_list, under, first_seen, gone, picture FROM fetched_list_item
             WHERE list = ?1 ORDER BY gone IS NOT NULL, place, title",
        )?;
        let rows = q.query_map(params![id], |r| {
            let gone: Option<i64> = r.get(7)?;
            Ok(Named {
                title: r.get(0)?,
                address: r.get(1)?,
                site: r.get(2)?,
                about: r.get(3)?,
                picture: r.get(8)?,
                is_list: r.get(4)?,
                under: r.get(5)?,
                new: gone.is_none() && r.get::<_, i64>(6)? > since,
                gone: gone.is_some(),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Feeds added to the lists that are followed, since each was last
    /// looked at.
    pub fn lists_added(&self) -> Result<Vec<Found>> {
        let mut out = Vec::new();
        for list in self.followed_lists()? {
            for named in self.list_names(&list.id)? {
                if named.new && !named.is_list {
                    out.push(Found { named, list: list.id.clone(), list_title: list.title.clone() });
                }
            }
        }
        Ok(out)
    }

    /// Look for feeds by name in every list kept on this device. Nobody is
    /// asked: this reads only what was already fetched.
    pub fn find_in_lists(&self, words: &str) -> Result<Vec<Found>> {
        let words: Vec<String> = words.split_whitespace().map(|w| w.to_lowercase()).collect();
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let mut q = self.store().db.prepare(
            "SELECT i.title, i.address, i.site, i.about, i.under, l.id, COALESCE(l.title, l.address), i.picture
             FROM fetched_list_item i JOIN fetched_list l ON l.id = i.list
             WHERE i.is_list = 0 AND i.gone IS NULL ORDER BY i.title",
        )?;
        let rows = q.query_map([], |r| {
            Ok(Found {
                named: Named {
                    title: r.get(0)?,
                    address: r.get(1)?,
                    site: r.get(2)?,
                    about: r.get(3)?,
                    picture: r.get(7)?,
                    is_list: false,
                    under: r.get(4)?,
                    new: false,
                    gone: false,
                },
                list: r.get(5)?,
                list_title: r.get(6)?,
            })
        })?;
        let mut in_title: Vec<Found> = Vec::new();
        let mut in_words: Vec<Found> = Vec::new();
        for found in rows {
            let found = found?;
            let title = found.named.title.to_lowercase();
            let about = found.named.about.as_deref().unwrap_or("").to_lowercase();
            if in_title.iter().chain(&in_words).any(|f| f.named.address == found.named.address) {
                continue;
            }
            if words.iter().all(|w| title.contains(w)) {
                in_title.push(found);
            } else if words.iter().all(|w| title.contains(w) || about.contains(w)) {
                in_words.push(found);
            }
        }
        in_title.extend(in_words);
        in_title.truncate(60);
        Ok(in_title)
    }

    /// Followed lists not fetched since a time, as (address).
    pub fn lists_due(&self, before: i64) -> Result<Vec<String>> {
        Ok(self.followed_lists()?.into_iter().filter(|l| l.fetched.is_none_or(|f| f < before)).map(|l| l.address).collect())
    }
}
