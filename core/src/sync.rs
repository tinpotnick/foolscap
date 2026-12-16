//! Two devices meeting (SPEC.md §8.3).
//!
//! One listens and one calls. Each says how far it has got with every
//! device's changes, and each sends the other what it lacks. Nothing is
//! remembered about what was sent before, so a meeting cut short is
//! simply held again.
//!
//! Everything after the first greeting is encrypted with a key both
//! hold (§8.2): what someone follows and hears says a good deal about
//! them, even on a home network. A caller without the key learns
//! nothing and changes nothing.
//!
//! This is written over anything that can be read and written, so that
//! it can be tested without a network.

use crate::store::{Levels, Op};
use crate::{err, hex, Error, Result};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};

/// The key a person's devices share: 32 random bytes.
pub type Key = [u8; 32];

const GREETING: &[u8; 10] = b"FOOLSCAP\x00\x01";
/// The most one message may be. A device's whole history of changes is
/// far smaller; anything larger is not one of ours.
const LARGEST: usize = 48 * 1024 * 1024;

pub fn new_key() -> Key {
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).expect("the system gave no random bytes");
    key
}

/// A name for the key that can be said in the open: devices use it to
/// find each other on the network without showing the key.
pub fn name_of(key: &Key) -> String {
    let mut h = Sha256::new();
    h.update(b"foolscap-household\n");
    h.update(key);
    hex(&h.finalize()[..8])
}

/// What a device holds, as a meeting needs it. The app's store is
/// behind a lock, and is taken only for as long as each of these runs.
pub trait Holder {
    /// This device's id, and a name a person would know it by.
    fn who(&self) -> (String, String);
    fn levels(&self) -> Result<Levels>;
    fn beyond(&self, theirs: &Levels) -> Result<Vec<Op>>;
    fn take(&self, ops: Vec<Op>) -> Result<usize>;
    /// What this device was invited with, if it is answering an invitation.
    fn invite(&self) -> Option<String> {
        None
    }
    /// Whether a device that holds the key may still be answered. One
    /// that was removed here is not, until it is invited again.
    fn admit(&self, _device: &str, _invite: Option<&str>) -> Result<()> {
        Ok(())
    }
}

/// What a meeting did.
#[derive(Debug, Clone, PartialEq)]
pub struct Met {
    /// The other device: its id and its name.
    pub device: String,
    pub name: String,
    /// Changes taken from it, and changes given to it.
    pub taken: usize,
    pub given: usize,
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "say", rename_all = "kebab-case")]
enum Said {
    /// The caller: who it is and how far it has got.
    Hello {
        device: String,
        name: String,
        levels: Levels,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        invite: Option<String>,
    },
    /// The listener: the same, and what the caller lacks.
    Welcome { device: String, name: String, levels: Levels, ops: Vec<Op> },
    /// The caller: what the listener lacks.
    Yours { ops: Vec<Op> },
    /// The listener: how many of those were new to it.
    Thanks { taken: usize },
    /// The listener, in place of a welcome: this caller is not answered, and why.
    Refused { why: String },
}

/// One side of an encrypted conversation.
struct Line<'a, S: Read + Write> {
    stream: &'a mut S,
    cipher: ChaCha20Poly1305,
    /// What both sides said at the start, bound into every message.
    about: Vec<u8>,
    /// 0 for the caller, 1 for the listener.
    side: u8,
    sent: u64,
    heard: u64,
}

fn frame_out(stream: &mut impl Write, bytes: &[u8]) -> Result<()> {
    stream.write_all(&(bytes.len() as u32).to_be_bytes()).map_err(lost)?;
    stream.write_all(bytes).map_err(lost)?;
    stream.flush().map_err(lost)
}

fn frame_in(stream: &mut impl Read) -> Result<Vec<u8>> {
    let mut length = [0u8; 4];
    stream.read_exact(&mut length).map_err(lost)?;
    let length = u32::from_be_bytes(length) as usize;
    if length > LARGEST {
        return err("the other device sent something too large to be from Foolscap");
    }
    let mut bytes = vec![0u8; length];
    stream.read_exact(&mut bytes).map_err(lost)?;
    Ok(bytes)
}

fn lost(e: std::io::Error) -> Error {
    Error(format!("the other device stopped answering ({e})"))
}

fn nonce(side: u8, count: u64) -> Nonce {
    let mut n = [0u8; 12];
    n[0] = side;
    n[4..].copy_from_slice(&count.to_be_bytes());
    Nonce::from(n)
}

impl<'a, S: Read + Write> Line<'a, S> {
    /// A key for this meeting alone, from the shared key and what each
    /// side said at random. An old meeting played back fits no new one.
    fn open(stream: &'a mut S, key: &Key, mine: &[u8; 16], theirs: &[u8; 16], side: u8) -> Self {
        let (caller, listener) = if side == 0 { (mine, theirs) } else { (theirs, mine) };
        let mut h = Sha256::new();
        h.update(b"foolscap-meeting\n");
        h.update(key);
        h.update(caller);
        h.update(listener);
        let cipher = ChaCha20Poly1305::new(&h.finalize());
        let about = [&caller[..], &listener[..]].concat();
        Line { stream, cipher, about, side, sent: 0, heard: 0 }
    }

    fn say(&mut self, said: &Said) -> Result<()> {
        let plain = serde_json::to_vec(said)?;
        let sealed = self
            .cipher
            .encrypt(&nonce(self.side, self.sent), Payload { msg: &plain, aad: &self.about })
            .map_err(|_| Error("a message could not be made ready to send".into()))?;
        self.sent += 1;
        frame_out(self.stream, &sealed)
    }

    fn hear(&mut self) -> Result<Said> {
        let sealed = frame_in(self.stream)?;
        let plain = self
            .cipher
            .decrypt(&nonce(1 - self.side, self.heard), Payload { msg: &sealed, aad: &self.about })
            .map_err(|_| Error("that device does not hold the same key as this one. Pair them again".into()))?;
        self.heard += 1;
        serde_json::from_slice(&plain).map_err(|_| Error("the other device said something this Foolscap does not understand. Update both".into()))
    }
}

fn random16() -> [u8; 16] {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("the system gave no random bytes");
    b
}

fn checked(ops: Vec<Op>) -> Result<Vec<Op>> {
    if ops.iter().all(Op::sound) {
        Ok(ops)
    } else {
        err("the other device sent a change that Foolscap did not write. Nothing was taken from it")
    }
}

/// Call a device that is listening, and swap.
pub fn call<S: Read + Write>(stream: &mut S, key: &Key, here: &dyn Holder) -> Result<Met> {
    let mine = random16();
    stream.write_all(GREETING).map_err(lost)?;
    frame_out(stream, &[name_of(key).as_bytes(), &mine[..]].concat())?;
    let answer = frame_in(stream)?;
    let Ok(theirs) = <[u8; 16]>::try_from(&answer[..]) else {
        return err("that device is not one of yours, or is not running Foolscap");
    };
    let mut line = Line::open(stream, key, &mine, &theirs, 0);
    let (device, name) = here.who();
    line.say(&Said::Hello { device, name, levels: here.levels()?, invite: here.invite() })?;
    let (device, name, levels, ops) = match line.hear()? {
        Said::Welcome { device, name, levels, ops } => (device, name, levels, ops),
        Said::Refused { why } => return Err(Error(why)),
        _ => return err("the other device answered out of turn"),
    };
    let taken = here.take(checked(ops)?)?;
    let mine = here.beyond(&levels)?;
    let given = mine.len();
    line.say(&Said::Yours { ops: mine })?;
    let Said::Thanks { .. } = line.hear()? else {
        return err("the other device answered out of turn");
    };
    Ok(Met { device, name, taken, given })
}

/// Answer a device that has called, and swap. A caller that does not
/// hold the key is told nothing and is given nothing.
pub fn answer<S: Read + Write>(stream: &mut S, key: &Key, here: &dyn Holder) -> Result<Met> {
    let mut greeting = [0u8; 10];
    stream.read_exact(&mut greeting).map_err(lost)?;
    if &greeting != GREETING {
        return err("something that is not Foolscap called");
    }
    let hello = frame_in(stream)?;
    let household = name_of(key);
    if hello.len() != household.len() + 16 || &hello[..household.len()] != household.as_bytes() {
        return err("a device that is not one of yours called, and was told nothing");
    }
    let theirs = <[u8; 16]>::try_from(&hello[household.len()..]).expect("sixteen bytes, checked above");
    let mine = random16();
    frame_out(stream, &mine)?;
    let mut line = Line::open(stream, key, &mine, &theirs, 1);
    let Said::Hello { device, name, levels, invite } = line.hear()? else {
        return err("the other device spoke out of turn");
    };
    if let Err(why) = here.admit(&device, invite.as_deref()) {
        line.say(&Said::Refused { why: why.0.clone() })?;
        return Err(why);
    }
    let ops = here.beyond(&levels)?;
    let given = ops.len();
    let (my_device, my_name) = here.who();
    line.say(&Said::Welcome { device: my_device, name: my_name, levels: here.levels()?, ops })?;
    let Said::Yours { ops } = line.hear()? else {
        return err("the other device spoke out of turn");
    };
    let taken = here.take(checked(ops)?)?;
    line.say(&Said::Thanks { taken })?;
    Ok(Met { device, name, taken, given })
}
