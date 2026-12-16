//! Everything that is yours, as one file (SPEC.md §8.6).
//!
//! A backup is the changes themselves, not a picture of where they led.
//! So bringing one in is the same act as meeting another device (§8.3):
//! changes not held are added, those already held are passed over, and
//! nothing here is undone. Doing it twice does nothing the second time.
//!
//! A backup file may have come from anywhere, so it is checked before
//! any of it is taken.

use crate::store::{Levels, Op};
use crate::{err, now, Library, Result};
use serde::{Deserialize, Serialize};

const KIND: &str = "foolscap-backup";
/// No file of changes is anywhere near this size; one that is, is not one.
pub const LARGEST: usize = 64 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct File {
    /// What the file is, so that something else is not mistaken for it.
    kind: String,
    /// The form of the file. Raised only if an older app could not read it.
    form: u32,
    /// When it was made, and on which device.
    made: i64,
    device: String,
    ops: Vec<Op>,
}

/// What bringing a backup in did.
#[derive(Debug, PartialEq)]
pub struct Taken {
    /// Changes not held before.
    pub changes: usize,
    /// Changes in the file that were held already.
    pub held: usize,
    /// Feeds now followed that were not before.
    pub feeds: Vec<String>,
}

/// Everything that is yours, as text.
pub fn write(library: &Library) -> Result<String> {
    let store = library.store();
    let file = File {
        kind: KIND.into(),
        form: 1,
        made: now(),
        device: store.device().to_string(),
        ops: store.ops_beyond(&Levels::new())?,
    };
    Ok(serde_json::to_string(&file)?)
}

/// Whether text looks like a backup, without taking any of it.
pub fn is_backup(text: &str) -> bool {
    let start = text.trim_start();
    start.starts_with('{') && start.len() > KIND.len() && start[..start.len().min(200)].contains(KIND)
}

/// Bring a backup in. It adds to what is here and takes nothing away.
pub fn read(library: &mut Library, text: &str) -> Result<Taken> {
    if text.len() > LARGEST {
        return err("that file is too large to be a Foolscap backup");
    }
    let Ok(file) = serde_json::from_str::<File>(text) else {
        return err("that file is not a Foolscap backup, or it has been damaged");
    };
    if file.kind != KIND {
        return err("that file is not a Foolscap backup");
    }
    if file.form != 1 {
        return err("that backup was made by a newer Foolscap than this one. Update this app, then bring it in");
    }
    if !file.ops.iter().all(Op::sound) {
        return err("that backup has something in it that Foolscap did not write. None of it was brought in");
    }
    let before: Vec<String> = library.feeds()?.into_iter().map(|f| f.id).collect();
    let all = file.ops.len();
    let changes = library.store_mut().receive(file.ops)?;
    let feeds = library.feeds()?.into_iter().map(|f| f.id).filter(|id| !before.contains(id)).collect();
    Ok(Taken { changes, held: all.saturating_sub(changes), feeds })
}
