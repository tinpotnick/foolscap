<h1 align="center">Foolscap</h1>

<p align="center">
  <b>A podcast player and feed reader that is yours.</b><br>
  No account. No server. No subscription. Nobody in the middle deciding what you see.
</p>

<p align="center">
  <a href="LICENSE"><img alt="MIT licence" src="https://img.shields.io/badge/licence-MIT-2f6f3a"></a>
  <img alt="Runs on Linux and Android" src="https://img.shields.io/badge/runs%20on-Linux%20%C2%B7%20Android-ab3c1d">
  <img alt="Built with Rust and Tauri" src="https://img.shields.io/badge/built%20with-Rust%20%C2%B7%20Tauri%202-665e54">
  <img alt="Works with Android Auto" src="https://img.shields.io/badge/in%20the%20car-Android%20Auto-37733f">
  <img alt="No account needed" src="https://img.shields.io/badge/account-none-8f4c9a">
</p>

<p align="center">
  <img alt="Foolscap on a computer: shelves on the left, a language course in the middle, a lesson open on the right and playing at 0.8 speed" src="docs/screens/desktop-study.png" width="900">
</p>

> **Early days.** Foolscap is used every day by the person who makes
> it, on a Linux computer and an Android phone. There is nothing to
> download yet: for now it is built from this code. If that is not for
> you, star the page and come back.

## Why

Most podcast apps treat everything as news: a list, newest first, to be
got through and cleared. That suits the news. It does not suit a history
series you want to keep, a serial with two hundred episodes, or a
language lesson you mean to hear ten times, slowly.

And most of them want you to sign in. Your subscriptions, what you
heard and when, live on someone else's computer, and the app's front
page is a chart they chose.

Foolscap is the other way round:

- **What you follow is treated the way you mean it.** Things live on
  shelves, and each shelf has its own rules.
- **Podcasts and blogs are the same thing.** Both are feeds. One app
  follows both, and nobody ranks them.
- **It goes where you listen.** On the computer, on the phone with the
  screen off, and on the car's screen with **Android Auto**.
- **It is all on your device.** There is no Foolscap server and no
  Foolscap account. The app talks to the feeds you follow and to nobody
  else, unless you ask it to.

## What is different

<table>
<tr>
<td width="33%" valign="top">
<img alt="The phone's first screen: News, Keep and Study, each a tray of covers with what is next" src="docs/screens/phone-shelves.png">
</td>
<td width="33%" valign="top">
<img alt="A shelf shown by feed: one pane for each podcast, with how many wait and the next episode" src="docs/screens/phone-by-feed.png">
</td>
<td width="33%" valign="top">
<img alt="The player on a lesson: slowed to 0.8, five and ten second skips, a stretch on repeat, clip and sleep" src="docs/screens/phone-player.png">
</td>
</tr>
<tr>
<td valign="top"><b>Shelves, not one long list.</b> News, Keep and Study to begin with; make your own.</td>
<td valign="top"><b>Serials stay in order.</b> A shelf can show each feed with the one episode that is next.</td>
<td valign="top"><b>A player for learning.</b> Slow it down, skip back five seconds, loop a phrase from A to B.</td>
</tr>
</table>

### Shelves that behave differently

Each shelf says how its contents are treated:

| | News | Keep | Study |
|---|---|---|---|
| When finished | it goes away | it stays | it stays |
| Order | newest first | each feed, with what is next | oldest first |
| When one ends | stop | stop | play it again |
| Speed and skips | 1×, 10 s back, 30 s on | the same | 0.8×, 5 s back, 10 s on |
| Downloads | the next few | only when asked | the next few |

Every one of those can be changed, shelf by shelf, and a single episode
can be kept on another shelf apart from its feed.

### A player made for hearing things more than once

- **A–B repeat:** mark two points and that stretch plays over and over.
- **Speed per shelf**, with the voice kept at its own pitch.
- **Skips per shelf:** five seconds back is right for a lesson, thirty
  on for a news show.
- **Find an episode by name** within a podcast or a shelf, among
  everything held, older and finished too.
- **A count of how often** you have heard or read each thing, and when.
- **Sleep timer**, and an "up next" line that plays across shelves.
- **Plays with the app off the screen** on Android, with lock screen and
  headphone controls.

### In the car, with Android Auto

Foolscap shows on the car's screen among its players, and nothing on
the phone needs touching:

- **Next** is what you would have played anyway: what is lined up, what
  was left part way, then each feed's next episode.
- **Shelves** open to their feeds, with covers, and each feed to its
  episodes in the shelf's own order.
- **On this phone** is what is downloaded, for a road with no signal.

What you choose plays from where you left it, at its shelf's speed, and
what follows it plays after it, so there is nothing to choose again
while driving. It works with the app closed, and what you heard in the
car is recorded when the app is next opened.

New, and not yet tried in a real car. Until Foolscap comes from an app
shop, Android Auto shows it only with "Unknown sources" switched on in
Android Auto's developer settings.

### A scrapbook

Cut out the last thirty seconds, or the stretch between A and B, or a
passage of an article, and keep it. Clips live in one scrapbook under
headings of your own, and each keeps its own audio so it still plays
when the episode has gone.

### Reading, as well as listening

<p align="center">
  <img alt="An article open beside its feed's list" src="docs/screens/desktop-reading.png" width="900">
</p>

- Follow any site with a feed: **RSS, Atom or JSON Feed**. Give the
  site's address and Foolscap finds the feed.
- Where a feed carries only the opening of each article, Foolscap can
  **fetch the whole article** from the site.
- **Pictures are held back until you ask**, once or for a whole shelf,
  so reading a thing does not tell ten other companies that you did.
- A feed's HTML is cleaned before it is shown: no scripts, no styles,
  no frames. A video in an article becomes a link to watch it.

### Finding things, without a chart

<p align="center">
  <img alt="Discover: a box for a name or an address, and lists to browse" src="docs/screens/desktop-discover.png" width="900">
</p>

- **Lists that people keep.** A list is an OPML file at an address:
  someone's own choice of feeds. Follow a list and you are shown what
  its keeper adds. Share a shelf of your own as one.
- **An open index** of lists by subject comes with the app: podcasts,
  news from large and small newsrooms, long reads, science, languages.
- **Search by name** looks in the lists on your device first. Apple's
  catalogue or [fyyd](https://fyyd.de) is asked only when you say so,
  and is sent the words you typed and nothing else.
- **Links open in it.** A `feed:` or `podcast:` link pressed in a
  browser, or an address shared to it, is shown in Foolscap.

### Private by construction

- **No account and no server.** There is nothing to sign in to because
  there is nowhere to sign in.
- **No tracking, no analytics, no adverts** in the app.
- **Works offline.** Downloads and articles are kept on the device, and
  what your shelves download waits for wi-fi unless you say otherwise.
- **Your devices keep in step without a cloud.** A computer shows a
  code, the phone's camera reads it, and from then on the two swap what
  each lacks whenever they are on the same wi-fi. Encrypted, and seen
  by nobody else.
- **Your data is yours to take.** A backup is one plain file holding
  everything that is yours; bring it in on another device and you have
  moved. OPML in and out, so arriving from another app, or leaving for
  one, is one file too.

## What is built, and what is not

Built and in daily use:

- Shelves and their rules; podcasts and articles together
- The player: speed, skips, A–B repeat, sleep timer, up next
- Downloads, and looking for new things in the background on Android
- Android Auto: choosing what to play from the car's screen (new, not
  yet tried in a real car)
- Clips and the scrapbook
- Discover: lists, the open index, search by name, a look before following
- Whole articles, pictures held back
- Backup to a file and back, OPML import and export
- Keeping a phone and a computer in step over your own wi-fi, encrypted,
  with nothing stored anywhere else (new, and little tried)
- A desktop app (Linux) and an Android app, from the same code
- A command line over the same core

Not built yet:

- **Recommendations from the feeds you follow** (a podcast's own
  "podroll").
- **Installers and app-store releases.** Windows and macOS should work,
  being Tauri, but have not been tried. There is no iOS app.

The design, the reasons for each decision, and what is and is not done
are in [SPEC.md](SPEC.md).

## Try it

You need [Rust](https://rustup.rs), Node.js, and the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) for your
system.

**The desktop app**

    cd app
    npm install
    npm run tauri dev

**The Android app** (with the Android SDK and NDK set up for Tauri)

    cd app
    npm run tauri android build -- --debug --apk --target aarch64

**The interface in a browser**, with nothing to rebuild between changes:

    cargo run -p foolscap-shell --example bridge -- /tmp/foolscap-dev app/ui
    # then open http://127.0.0.1:7879/

**The command line**

    cargo build
    alias foolscap=$PWD/target/debug/foolscap

    foolscap add https://podcasts.files.bbci.co.uk/b006qykl.rss --shelf Keep
    foolscap add simonwillison.net          # a site's address will do
    foolscap list Keep -n 5
    foolscap shelf set Study speed 0.7
    foolscap import pocketcasts.opml --shelf News
    foolscap export -o mine.opml
    foolscap backup -o everything.json      # all that is yours, as one file
    foolscap restore everything.json        # adds to what is here

It keeps its store in `~/.local/share/foolscap`, or the folder given
with `-C`. The command line plays nothing; it is the part underneath.

## How it is made

| Folder | What is in it |
|---|---|
| `core/` | Feeds, shelves and state, in Rust. What is yours is recorded as numbered changes, ready to be shared between devices. No interface. |
| `cli/` | The core on the command line. |
| `shell/` | Everything the app does short of drawing it, and a small bridge for working on the interface in a browser. |
| `app/ui` | The interface: plain HTML, CSS and JavaScript. No framework and no build step. |
| `app/src-tauri` | The window, with [Tauri 2](https://tauri.app). On Android, a media service that plays with the app closed. |
| `index/` | The open index: lists of feeds by subject, as OPML. |

Two test suites, both to pass before a change goes in: `cargo test`, and
`npm run test:screens` in `app/` (Playwright, against the real
interface). The tests never touch the network.

## Helping

Faults and ideas are welcome as
[issues](https://github.com/tinpotnick/foolscap/issues). If you would
like to change something, read [SPEC.md](SPEC.md) first: it is the
record of what was decided and why, and a change in behaviour starts
there. Lists for the open index are especially welcome: see
[index/README.md](index/README.md).

If Foolscap is useful to you, you can
[buy me a coffee](https://buymeacoffee.com/tinpotnick).

## Licence

[MIT](LICENSE). The pictures above show feeds from the BBC, the
Guardian, Aeon, Song Exploder, Snap Judgment and Coffee Break Languages;
their names and covers are their own.

<sub>Keywords: podcast player, podcast app, podcatcher, RSS reader, feed
reader, Atom, JSON Feed, OPML, offline, local-first, privacy, no
account, open source, self-contained, language learning, A–B repeat,
variable speed, Android Auto, car, Tauri, Rust, Android, Linux.</sub>
