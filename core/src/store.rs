//! What is yours, kept as numbered changes (SPEC.md §7.2).
//!
//! A device never records "the current state". It records each change it
//! makes as an op, numbered 1, 2, 3… Two devices holding the same ops
//! arrive at the same state, whatever order the ops came in.
//!
//! The state itself is deliberately plain: every thing (a shelf, a feed,
//! an entry) is a set of named fields, and for each field the latest write
//! wins. "Latest" is by `lamport`, a counter that every op sets one higher
//! than anything its author had seen, so it does not depend on clocks.

use crate::{now, random_id, Result};
use rusqlite::{params, Connection, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Op {
    /// The device that made the change.
    pub device: String,
    /// That device's counter, with no gaps.
    pub seq: u64,
    /// One more than the highest the author had seen anywhere.
    pub lamport: u64,
    /// The author's clock, in seconds. For showing, never for ordering.
    pub wall: i64,
    pub body: Body,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "op", rename_all = "kebab-case")]
pub enum Body {
    /// Set one field of one thing. The latest write wins.
    Set {
        thing: String,
        field: String,
        value: Value,
    },
    /// An entry was heard or read to the end. Each one counts, so "heard
    /// three times" is three of these and devices never disagree about it.
    /// It also marks the entry as finished.
    Heard { entry: String },
}

impl Op {
    /// Whether this is a change a Foolscap would write. Changes that come
    /// from outside (a backup file, another device) are checked before
    /// any is taken: numbers are kept to what JSON holds exactly.
    pub fn sound(&self) -> bool {
        const MOST: u64 = 1 << 53;
        !self.device.is_empty()
            && self.device.len() <= 64
            && self.device.chars().all(|c| c.is_ascii_alphanumeric())
            && (1..MOST).contains(&self.seq)
            && (1..MOST).contains(&self.lamport)
            && match &self.body {
                Body::Set { thing, field, .. } => !thing.is_empty() && !field.is_empty(),
                Body::Heard { entry } => !entry.is_empty(),
            }
    }
}

/// How far a holder has got with each device's ops: device → highest seq
/// held with none missing.
pub type Levels = BTreeMap<String, u64>;

pub struct Store {
    pub(crate) db: Connection,
    device: String,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS ops (
    device TEXT NOT NULL, seq INTEGER NOT NULL, lamport INTEGER NOT NULL,
    wall INTEGER NOT NULL, body TEXT NOT NULL,
    PRIMARY KEY (device, seq)
);
-- Ops that arrived before the ones they follow.
CREATE TABLE IF NOT EXISTS waiting (
    device TEXT NOT NULL, seq INTEGER NOT NULL, op TEXT NOT NULL,
    PRIMARY KEY (device, seq)
);
-- The state the ops add up to. Could be rebuilt from `ops` alone.
CREATE TABLE IF NOT EXISTS field (
    thing TEXT NOT NULL, field TEXT NOT NULL, value TEXT NOT NULL,
    lamport INTEGER NOT NULL, device TEXT NOT NULL,
    PRIMARY KEY (thing, field)
);
CREATE TABLE IF NOT EXISTS heard (
    entry TEXT NOT NULL, device TEXT NOT NULL, seq INTEGER NOT NULL,
    wall INTEGER NOT NULL,
    PRIMARY KEY (device, seq)
);
CREATE INDEX IF NOT EXISTS heard_entry ON heard (entry);
";

impl Store {
    pub fn open(path: &Path) -> Result<Store> {
        Store::with(Connection::open(path)?)
    }

    pub fn in_memory() -> Result<Store> {
        Store::with(Connection::open_in_memory()?)
    }

    fn with(db: Connection) -> Result<Store> {
        db.execute_batch(SCHEMA)?;
        let device = match meta(&db, "device")? {
            Some(d) => d,
            None => {
                let d = random_id();
                db.execute("INSERT INTO meta VALUES ('device', ?1)", [&d])?;
                d
            }
        };
        Ok(Store { db, device })
    }

    /// This device's id.
    pub fn device(&self) -> &str {
        &self.device
    }

    /// Record a change made here.
    pub fn record(&mut self, body: Body) -> Result<()> {
        let device = self.device.clone();
        let tx = self.db.transaction()?;
        let seq = level(&tx, &device)? + 1;
        let lamport = lamport(&tx)? + 1;
        let op = Op { device, seq, lamport, wall: now(), body };
        apply(&tx, &op)?;
        tx.commit()?;
        Ok(())
    }

    /// Set one field of one thing.
    pub fn set(&mut self, thing: &str, field: &str, value: Value) -> Result<()> {
        // Writing what is already there would only grow the log.
        if self.get(thing, field)?.as_ref() == Some(&value) {
            return Ok(());
        }
        self.record(Body::Set { thing: thing.into(), field: field.into(), value })
    }

    pub fn get(&self, thing: &str, field: &str) -> Result<Option<Value>> {
        let text: Option<String> = self
            .db
            .query_row(
                "SELECT value FROM field WHERE thing = ?1 AND field = ?2",
                [thing, field],
                |r| r.get(0),
            )
            .optional()?;
        Ok(match text {
            Some(t) => Some(serde_json::from_str(&t)?),
            None => None,
        })
    }

    /// Every thing whose name starts with `prefix`, with all its fields.
    pub fn things(&self, prefix: &str) -> Result<BTreeMap<String, serde_json::Map<String, Value>>> {
        let mut q = self.db.prepare(
            "SELECT thing, field, value FROM field
             WHERE thing >= ?1 AND thing < ?1 || x'ff' ORDER BY thing",
        )?;
        let mut out: BTreeMap<String, serde_json::Map<String, Value>> = BTreeMap::new();
        let rows = q.query_map([prefix], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
        })?;
        for row in rows {
            let (thing, field, value) = row?;
            out.entry(thing).or_default().insert(field, serde_json::from_str(&value)?);
        }
        Ok(out)
    }

    /// How far this store has got with each device's ops.
    pub fn levels(&self) -> Result<Levels> {
        let mut q = self.db.prepare("SELECT device, max(seq) FROM ops GROUP BY device")?;
        let rows = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u64>(1)?)))?;
        let mut out = Levels::new();
        for row in rows {
            let (d, s) = row?;
            out.insert(d, s);
        }
        Ok(out)
    }

    /// The ops held here that a holder at `theirs` lacks.
    pub fn ops_beyond(&self, theirs: &Levels) -> Result<Vec<Op>> {
        let mut q = self
            .db
            .prepare("SELECT device, seq, lamport, wall, body FROM ops ORDER BY device, seq")?;
        let rows = q.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, u64>(1)?,
                r.get::<_, u64>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (device, seq, lamport, wall, body) = row?;
            if seq > theirs.get(&device).copied().unwrap_or(0) {
                out.push(Op { device, seq, lamport, wall, body: serde_json::from_str(&body)? });
            }
        }
        Ok(out)
    }

    /// Take in ops from another device. Ones already held are ignored; ones
    /// that arrive ahead of their predecessors wait until those come.
    /// Returns how many were newly applied.
    pub fn receive(&mut self, ops: Vec<Op>) -> Result<usize> {
        let tx = self.db.transaction()?;
        for op in &ops {
            if op.seq > level(&tx, &op.device)? {
                tx.execute(
                    "INSERT OR IGNORE INTO waiting VALUES (?1, ?2, ?3)",
                    params![op.device, op.seq, serde_json::to_string(op)?],
                )?;
            }
        }
        // Apply whatever is now next in line, until nothing more is.
        let mut applied = 0;
        loop {
            let next: Vec<String> = {
                let mut q = tx.prepare(
                    "SELECT w.op FROM waiting w WHERE w.seq = 1 + coalesce(
                        (SELECT max(seq) FROM ops o WHERE o.device = w.device), 0)",
                )?;
                let rows = q.query_map([], |r| r.get::<_, String>(0))?;
                rows.collect::<std::result::Result<_, _>>()?
            };
            if next.is_empty() {
                break;
            }
            for text in next {
                let op: Op = serde_json::from_str(&text)?;
                apply(&tx, &op)?;
                tx.execute(
                    "DELETE FROM waiting WHERE device = ?1 AND seq <= ?2",
                    params![op.device, op.seq],
                )?;
                applied += 1;
            }
        }
        tx.commit()?;
        Ok(applied)
    }

    /// How many times an entry has been finished, and when last.
    pub fn heard(&self, entry: &str) -> Result<(u32, Option<i64>)> {
        Ok(self.db.query_row(
            "SELECT count(*), max(wall) FROM heard WHERE entry = ?1",
            [entry],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?)
    }
}

fn meta(db: &Connection, key: &str) -> Result<Option<String>> {
    Ok(db
        .query_row("SELECT value FROM meta WHERE key = ?1", [key], |r| r.get(0))
        .optional()?)
}

fn level(tx: &Transaction, device: &str) -> Result<u64> {
    Ok(tx.query_row(
        "SELECT coalesce(max(seq), 0) FROM ops WHERE device = ?1",
        [device],
        |r| r.get(0),
    )?)
}

fn lamport(tx: &Transaction) -> Result<u64> {
    Ok(tx.query_row("SELECT coalesce(max(lamport), 0) FROM ops", [], |r| r.get(0))?)
}

/// Add an op to the log and to the state. The caller has checked it is the
/// next one from its device.
fn apply(tx: &Transaction, op: &Op) -> Result<()> {
    tx.execute(
        "INSERT INTO ops VALUES (?1, ?2, ?3, ?4, ?5)",
        params![op.device, op.seq, op.lamport, op.wall, serde_json::to_string(&op.body)?],
    )?;
    match &op.body {
        Body::Set { thing, field, value } => write(tx, thing, field, value, op)?,
        Body::Heard { entry } => {
            tx.execute(
                "INSERT INTO heard VALUES (?1, ?2, ?3, ?4)",
                params![entry, op.device, op.seq, op.wall],
            )?;
            write(tx, &format!("entry/{entry}"), "done", &Value::Bool(true), op)?;
        }
    }
    Ok(())
}

/// The latest write wins: higher lamport, and on a tie the higher device id.
fn write(tx: &Transaction, thing: &str, field: &str, value: &Value, op: &Op) -> Result<()> {
    tx.execute(
        "INSERT INTO field VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (thing, field) DO UPDATE
         SET value = excluded.value, lamport = excluded.lamport, device = excluded.device
         WHERE excluded.lamport > field.lamport
            OR (excluded.lamport = field.lamport AND excluded.device > field.device)",
        params![thing, field, serde_json::to_string(value)?, op.lamport, op.device],
    )?;
    Ok(())
}
