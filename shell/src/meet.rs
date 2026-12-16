//! Keeping this person's devices in step (SPEC.md §8).
//!
//! A computer listens; a phone calls, since a phone cannot listen when
//! its app is off the screen. They hold one key between them, given by
//! a code shown on one and read by the other. The meeting itself is in
//! the core (`sync`); this is who calls whom, when, and where.

use super::{plain, Reply, Shell};
use foolscap_core::store::{Levels, Op};
use foolscap_core::sync::{self, Holder, Key, Met};
use serde_json::{json, Map, Value};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

/// Where a listening device is looked for when its address has changed.
/// The same number is tried first for the meeting itself.
pub const PORT: u16 = 47873;
/// How often a device that calls does so by itself.
const EVERY: Duration = Duration::from_secs(120);
/// How long to wait on a device that may not be there.
const PATIENCE: Duration = Duration::from_secs(3);
/// How long any one step of a meeting may take.
const STEP: Duration = Duration::from_secs(30);

const KEY: &str = "sync-key";
const NAME: &str = "sync-name";
const PEERS: &str = "sync-peers";
const AT: &str = "sync-port";
/// The invitation in the code now on show: a device that presents it is
/// let back in though it was removed.
const INVITE: &str = "sync-invite";
/// The invitation this device accepted, presented when it calls.
const INVITED: &str = "sync-invited";
/// After a change here, the others are called this soon, not at the next round.
const SOON: Duration = Duration::from_secs(15);

impl Holder for Shell {
    fn who(&self) -> (String, String) {
        let library = self.library();
        (library.store().device().to_string(), name(&library))
    }
    fn levels(&self) -> foolscap_core::Result<Levels> {
        self.library().store().levels()
    }
    fn beyond(&self, theirs: &Levels) -> foolscap_core::Result<Vec<Op>> {
        self.library().store().ops_beyond(theirs)
    }
    fn invite(&self) -> Option<String> {
        self.library().local(INVITED).ok().flatten()
    }
    fn admit(&self, device: &str, invite: Option<&str>) -> foolscap_core::Result<()> {
        let mut peers = self.peers();
        let Some(peer) = peers.get_mut(device) else { return Ok(()) };
        if peer["removed"] != true {
            return Ok(());
        }
        let current = self.library().local(INVITE).ok().flatten();
        if invite.is_some() && invite == current.as_deref() {
            peer["removed"] = Value::Null;
            self.keep_peers(&peers);
            return Ok(());
        }
        Err(foolscap_core::Error(format!("It was removed on {}, and no longer syncs with it. To sync again, scan that device's code", name(&self.library()))))
    }
    fn take(&self, ops: Vec<Op>) -> foolscap_core::Result<usize> {
        let taken = self.library().store_mut().receive(ops)?;
        if taken > 0 {
            // What was followed elsewhere is fetched here, and the page told.
            let mut work = self.work();
            work.changed += 1;
            work.nudged = true;
            self.wake.notify_all();
        }
        Ok(taken)
    }
}

/// What a person would call this device.
fn name(library: &foolscap_core::Library) -> String {
    if let Ok(Some(name)) = library.local(NAME) {
        return name;
    }
    if cfg!(target_os = "android") {
        return "Phone".into();
    }
    std::fs::read_to_string("/proc/sys/kernel/hostname")
        .ok()
        .or_else(|| std::env::var("COMPUTERNAME").ok())
        .or_else(|| std::env::var("HOSTNAME").ok())
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty() && n != "localhost")
        .unwrap_or_else(|| "Computer".into())
}

fn unhex(text: &str) -> Option<Key> {
    if text.len() != 64 || !text.is_ascii() {
        return None;
    }
    let mut key = [0u8; 32];
    for (i, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(key)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// This device's address on the network it is on. Nothing is sent: the
/// system is only asked which of its addresses it would send from.
fn addresses() -> Vec<String> {
    // Where the tests run, this machine is the whole network.
    if std::env::var_os("FOOLSCAP_STAY_HOME").is_some() {
        return vec!["127.0.0.1".into()];
    }
    let Ok(socket) = UdpSocket::bind("0.0.0.0:0") else { return Vec::new() };
    match socket.connect("192.0.2.1:9").and_then(|_| socket.local_addr()) {
        Ok(at) if !at.ip().is_loopback() && !at.ip().is_unspecified() => vec![at.ip().to_string()],
        _ => Vec::new(),
    }
}

/// What a pairing code holds.
struct Code {
    key: Key,
    invite: String,
    addresses: Vec<String>,
    port: u16,
    name: String,
    device: String,
}

/// Letters, digits and a few marks pass as they are; the rest as %XX.
fn escaped(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn unescaped(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match (bytes[i], text.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(byte)) => {
                out.push(byte);
                i += 3;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).chars().filter(|c| !c.is_control()).take(60).collect()
}

impl Code {
    fn link(&self) -> String {
        format!(
            "foolscap://pair?k={}&t={}&a={}&p={}&d={}&n={}",
            hex(&self.key),
            self.invite,
            self.addresses.join(","),
            self.port,
            self.device,
            escaped(&self.name)
        )
    }

    /// Read a code. It came from a camera or was pasted, so nothing in
    /// it is taken on trust: addresses must be addresses and no more.
    fn read(link: &str) -> Result<Code, String> {
        let wrong = || "That is not a Foolscap pairing code. Show the code again on the other device, and read or copy all of it".to_string();
        let rest = link.trim().strip_prefix("foolscap://pair?").ok_or_else(wrong)?;
        let mut parts: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
        for pair in rest.split('&') {
            let (name, value) = pair.split_once('=').ok_or_else(wrong)?;
            parts.insert(name, value);
        }
        let key = parts.get("k").and_then(|k| unhex(k)).ok_or_else(wrong)?;
        let port: u16 = parts.get("p").and_then(|p| p.parse().ok()).filter(|p| *p > 0).ok_or_else(wrong)?;
        let addresses: Vec<String> = parts
            .get("a")
            .map(|a| a.split(',').filter_map(|one| one.parse::<IpAddr>().ok()).map(|ip| ip.to_string()).take(4).collect())
            .unwrap_or_default();
        let device: String = parts.get("d").copied().unwrap_or_default().chars().filter(char::is_ascii_alphanumeric).take(64).collect();
        if device.is_empty() {
            return Err(wrong());
        }
        let invite: String = parts.get("t").copied().unwrap_or_default().chars().filter(char::is_ascii_alphanumeric).take(64).collect();
        Ok(Code { key, invite, addresses, port, name: unescaped(parts.get("n").copied().unwrap_or("Computer")), device })
    }
}

impl Shell {
    fn key(&self) -> Option<Key> {
        self.library().local(KEY).ok().flatten().and_then(|k| unhex(&k))
    }

    fn peers(&self) -> Map<String, Value> {
        self.library()
            .local(PEERS)
            .ok()
            .flatten()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    fn keep_peers(&self, peers: &Map<String, Value>) {
        let _ = self.library().set_local(PEERS, Some(&Value::Object(peers.clone()).to_string()));
    }

    /// Note how a meeting went, for the page to show.
    fn noted(&self, device: &str, change: impl FnOnce(&mut Value)) {
        let mut peers = self.peers();
        let peer = peers.entry(device.to_string()).or_insert_with(|| json!({}));
        change(peer);
        self.keep_peers(&peers);
        self.work().changed += 1;
    }

    fn met(&self, met: &Met, from: Option<IpAddr>) {
        self.noted(&met.device, |peer| {
            peer["name"] = json!(met.name);
            peer["met"] = json!(foolscap_core::now());
            peer["problem"] = Value::Null;
            if let Some(ip) = from {
                peer["seen"] = json!(ip.to_string());
            }
        });
    }

    /// From now on this device may be called by the person's others.
    /// It listens only once it holds a key: until then there is nobody
    /// it would answer.
    pub fn listen(self: &Arc<Shell>) {
        let _ = self.me.set(Arc::downgrade(self));
        self.listen_if_paired();
    }

    fn listen_if_paired(&self) {
        let Some(me) = self.me.get().cloned() else { return };
        if self.key().is_none() || self.work().listening.is_some() {
            return;
        }
        // The port it had before, so that devices that knew it still do.
        let before: Option<u16> = self.library().local(AT).ok().flatten().and_then(|p| p.parse().ok());
        // Where the tests run, only this machine may call.
        let home = std::env::var_os("FOOLSCAP_STAY_HOME").is_some();
        let on = if home { "127.0.0.1" } else { "0.0.0.0" };
        let Some(listener) = [before.unwrap_or(PORT), PORT, 0].iter().find_map(|port| TcpListener::bind((on, *port)).ok()) else {
            return;
        };
        let Ok(port) = listener.local_addr().map(|a| a.port()) else { return };
        let _ = self.library().set_local(AT, Some(&port.to_string()));
        self.work().listening = Some(port);
        let answering = me.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let Some(shell) = answering.upgrade() else { return };
                std::thread::spawn(move || shell.answer_call(stream));
            }
        });
        // And says where it is to one of its own that asks (§8.4).
        if home {
            return;
        }
        if let Ok(socket) = UdpSocket::bind(("0.0.0.0", PORT)) {
            std::thread::spawn(move || found_by(socket, me, port));
        }
    }

    fn answer_call(&self, mut stream: TcpStream) {
        let Some(key) = self.key() else { return };
        let _ = stream.set_read_timeout(Some(STEP));
        let _ = stream.set_write_timeout(Some(STEP));
        let from = stream.peer_addr().ok().map(|a| a.ip());
        if let Ok(met) = sync::answer(&mut stream, &key, self) {
            self.met(&met, from);
        }
    }

    /// Call each device this one knows how to reach, if it is time to.
    pub(crate) fn meet_due(&self) {
        // Sooner when something has changed here that the others lack.
        let wait = if self.work().unsent { SOON } else { EVERY };
        if self.work().called.is_some_and(|at| at.elapsed() < wait) {
            return;
        }
        let _ = self.meet_all(None);
    }

    /// Call every device this one was paired to by its code. Gives how
    /// many were met, or what stood in the way of the first that was not.
    fn meet_all(&self, only: Option<&str>) -> Result<usize, String> {
        let Some(key) = self.key() else { return Ok(0) };
        {
            let mut work = self.work();
            work.called = Some(Instant::now());
            work.unsent = false;
        }
        let mut met = 0;
        let mut trouble = None;
        for (device, peer) in self.peers() {
            if only.is_some_and(|one| one != device) || peer["removed"] == true {
                continue;
            }
            let Some(port) = peer["port"].as_u64().map(|p| p as u16) else { continue };
            let addresses: Vec<String> = peer["addresses"].as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
            match self.meet_one(&key, &device, &addresses, port) {
                Ok(()) => met += 1,
                Err(why) => {
                    self.noted(&device, |peer| peer["problem"] = json!(why));
                    trouble.get_or_insert(why);
                }
            }
        }
        match trouble {
            Some(why) if met == 0 => Err(why),
            _ => Ok(met),
        }
    }

    fn meet_one(&self, key: &Key, device: &str, addresses: &[String], port: u16) -> Result<(), String> {
        let places: Vec<SocketAddr> = addresses.iter().filter_map(|a| a.parse().ok()).map(|ip: IpAddr| SocketAddr::new(ip, port)).collect();
        let mut stream = places.iter().find_map(|at| TcpStream::connect_timeout(at, PATIENCE).ok());
        if stream.is_none() {
            // Not where it was: ask the network where it is now.
            if let Some(at) = look_for(key, device) {
                stream = TcpStream::connect_timeout(&at, PATIENCE).ok();
            }
        }
        let Some(mut stream) = stream else {
            return Err("It could not be found. Check that Foolscap is open on it and that both are on the same wi-fi".into());
        };
        let _ = stream.set_read_timeout(Some(STEP));
        let _ = stream.set_write_timeout(Some(STEP));
        let at = stream.peer_addr().ok();
        let met = plain(sync::call(&mut stream, key, self))?;
        if met.device != device {
            // The address now belongs to another of the person's devices: it is met all the same.
            self.met(&met, None);
            return Ok(());
        }
        self.met(&met, None);
        if let Some(at) = at {
            self.noted(device, |peer| {
                peer["addresses"] = json!([at.ip().to_string()]);
                peer["port"] = json!(at.port());
            });
        }
        Ok(())
    }

    // ---- What the page asks ---------------------------------------------

    /// Whether this device keeps in step with others, and how that is going.
    pub(crate) fn devices(&self) -> Reply {
        let paired = self.key().is_some();
        let listening = self.work().listening;
        let mut peers: Vec<Value> = self
            .peers()
            .into_iter()
            .filter(|(_, peer)| peer["removed"] != true)
            .map(|(device, peer)| json!({ "device": device, "name": peer["name"].as_str().unwrap_or("A device"), "met": peer["met"], "problem": peer["problem"], "called": peer["port"].is_u64() }))
            .collect();
        peers.sort_by_key(|p| std::cmp::Reverse(p["met"].as_i64().unwrap_or(0)));
        Ok(json!({
            "paired": paired,
            "name": name(&self.library()),
            "canShow": self.me.get().is_some(),
            "listening": listening,
            "peers": peers,
            "firewall": listening.filter(|_| cfg!(target_os = "linux")).map(firewall),
        }))
    }

    /// The code another device reads to join this one. Makes the key if
    /// there is none yet, and begins to listen.
    pub(crate) fn pair_show(&self) -> Reply {
        if self.me.get().is_none() {
            return Err("A phone cannot be the one that shows the code, because it cannot be called when the app is closed. Show the code on a computer, and read it with this phone".into());
        }
        if self.key().is_none() {
            plain(self.library().set_local(KEY, Some(&hex(&sync::new_key()))))?;
        }
        self.listen_if_paired();
        let Some(port) = self.work().listening else {
            return Err("This computer could not begin to listen for your other devices. Close anything else using the network and try again".into());
        };
        let (device, name) = self.who();
        // The invitation stands until a device is removed: shown again, the code is the same.
        // Asked for on a line of its own: the store is let go before it is written to.
        let held = self.library().local(INVITE).ok().flatten();
        let invite = match held {
            Some(invite) => invite,
            None => {
                let invite = foolscap_core::random_id();
                plain(self.library().set_local(INVITE, Some(&invite)))?;
                invite
            }
        };
        let code = Code { key: self.key().ok_or("the key could not be kept")?, invite, addresses: addresses(), port, name, device };
        if code.addresses.is_empty() {
            return Err("This computer is not on a network. Join the wi-fi your phone is on, then show the code again".into());
        }
        let link = code.link();
        let qr = qrcode::QrCode::new(link.as_bytes()).map_err(|e| format!("the code could not be drawn ({e})"))?;
        let width = qr.width();
        let dark: Vec<bool> = qr.to_colors().into_iter().map(|c| c == qrcode::Color::Dark).collect();
        let rows: Vec<String> = dark.chunks(width).map(|row| row.iter().map(|d| if *d { '1' } else { '0' }).collect()).collect();
        Ok(json!({ "link": link, "rows": rows, "name": code.name, "address": code.addresses[0], "port": port, "firewall": cfg!(target_os = "linux").then(|| firewall(port)) }))
    }

    /// Join the device whose code this is, and meet it there and then.
    /// Nothing is kept unless that first meeting works.
    pub(crate) fn pair_join(&self, link: &str) -> Reply {
        let code = Code::read(link)?;
        let held = self.key();
        if held.is_some_and(|k| k != code.key) {
            return Err("This device already keeps in step with others, with a different key. Stop keeping in step here first, then read the code again".into());
        }
        if code.device == self.who().0 {
            return Err("That is this device's own code. Read it with the other device".into());
        }
        let before = self.peers();
        let invited = self.library().local(INVITED).ok().flatten();
        plain(self.library().set_local(KEY, Some(&hex(&code.key))))?;
        plain(self.library().set_local(INVITED, (!code.invite.is_empty()).then_some(code.invite.as_str())))?;
        // Removed here before, and now asked for again.
        self.noted(&code.device, |peer| peer["removed"] = Value::Null);
        match self.meet_one(&code.key, &code.device, &code.addresses, code.port) {
            Ok(()) => {
                self.listen_if_paired();
                Ok(json!({ "name": code.name }))
            }
            Err(why) => {
                if held.is_none() {
                    plain(self.library().set_local(KEY, None))?;
                }
                self.keep_peers(&before);
                plain(self.library().set_local(INVITED, invited.as_deref()))?;
                Err(format!("{} was not reached, so nothing was changed. {why}", code.name))
            }
        }
    }

    pub(crate) fn meet_now(&self, only: Option<&str>) -> Reply {
        if self.key().is_none() {
            return Err("This device does not sync with any other yet".into());
        }
        let calls = self.peers().values().any(|p| p["port"].is_u64() && p["removed"] != true);
        if !calls {
            return Ok(json!({ "met": 0, "waits": true }));
        }
        Ok(json!({ "met": self.meet_all(only)? }))
    }

    /// Stop syncing with one device. A device this one calls is simply
    /// no longer called. One that calls this device is turned away from
    /// now on, until it scans this device's code again. With none left,
    /// this device forgets the key too.
    pub(crate) fn peer_remove(&self, device: &str) -> Reply {
        let mut peers = self.peers();
        let Some(peer) = peers.get_mut(device) else { return Err("That device is not one this one syncs with".into()) };
        *peer = json!({ "name": peer["name"], "removed": true });
        self.keep_peers(&peers);
        // The invitation it came in by is spent: the next code shown carries a new one.
        plain(self.library().set_local(INVITE, None))?;
        if peers.values().all(|p| p["removed"] == true) && self.me.get().is_none() {
            // A device that only calls, with nobody left to call.
            let mut library = self.library();
            plain(library.set_local(KEY, None))?;
            plain(library.set_local(PEERS, None))?;
            plain(library.set_local(INVITED, None))?;
        }
        self.work().changed += 1;
        Ok(Value::Null)
    }

    /// Stop keeping in step, on this device. What is here stays here.
    pub(crate) fn pair_leave(&self) -> Reply {
        let mut library = self.library();
        plain(library.set_local(KEY, None))?;
        plain(library.set_local(PEERS, None))?;
        plain(library.set_local(INVITED, None))?;
        plain(library.set_local(INVITE, None))?;
        drop(library);
        self.work().changed += 1;
        Ok(Value::Null)
    }
}

fn firewall(port: u16) -> String {
    format!("sudo firewall-cmd --permanent --add-port={port}/tcp --add-port={PORT}/udp && sudo firewall-cmd --reload")
}

/// Answer one of the person's own devices asking where this one is. The
/// question names the key without showing it; anything else is ignored.
fn found_by(socket: UdpSocket, shell: Weak<Shell>, port: u16) {
    let mut asked = [0u8; 128];
    loop {
        let Ok((length, from)) = socket.recv_from(&mut asked) else { return };
        let Some(shell) = shell.upgrade() else { return };
        let Some(key) = shell.key() else { continue };
        if asked[..length] == *format!("foolscap? {}", sync::name_of(&key)).as_bytes() {
            let _ = socket.send_to(format!("foolscap! {} {port} {}", sync::name_of(&key), shell.who().0).as_bytes(), from);
        }
    }
}

/// Ask the network where a device is. Gives where it answered from.
fn look_for(key: &Key, device: &str) -> Option<SocketAddr> {
    // Where the tests run, nothing is asked of the network around them.
    if std::env::var_os("FOOLSCAP_STAY_HOME").is_some() {
        return None;
    }
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.set_broadcast(true).ok()?;
    socket.set_read_timeout(Some(Duration::from_millis(400))).ok()?;
    let household = sync::name_of(key);
    let until = Instant::now() + Duration::from_secs(2);
    let mut answer = [0u8; 160];
    while Instant::now() < until {
        socket.send_to(format!("foolscap? {household}").as_bytes(), (Ipv4Addr::BROADCAST, PORT)).ok()?;
        while let Ok((length, from)) = socket.recv_from(&mut answer) {
            let said = String::from_utf8_lossy(&answer[..length]).to_string();
            let mut parts = said.split(' ');
            if parts.next() == Some("foolscap!") && parts.next() == Some(household.as_str()) {
                let port: Option<u16> = parts.next().and_then(|p| p.parse().ok());
                if let (Some(port), Some(who)) = (port, parts.next()) {
                    if who == device {
                        return Some(SocketAddr::new(from.ip(), port));
                    }
                }
            }
        }
    }
    None
}
