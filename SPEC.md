# Foolscap — a podcast player and feed reader that is yours

Draft 61, 2026-12-31. Built: the playback spike (§9.1), the core with its
command line (§10 step 2), and a first desktop app (§10 step 3, §9.2). This is the design and the record
of decisions; change it first when behaviour changes.

## 1. The idea

A podcast player and a feed reader in one app, on your phone and your
computer, with no account and no server.

Three things set it apart from what exists:

1. **It does not assume everything is news.** Other players treat every
   episode the same way: listen once, done, archived, gone. Foolscap lets
   each shelf say how its contents are listened to: news to get through, a
   music show to come back to, an Arabic lesson to hear ten times.
2. **Nobody in the middle decides what you see.** There is no ranking, no
   "for you", no chart from one company. You find things through lists
   that people publish and through what the feeds you already follow
   recommend.
3. **You can keep the part that mattered.** A passage of an article or a
   stretch of audio can be cut out and kept, with a note, in one scrapbook
   for both.

It has to be a good player and a good reader first. The scrapbook is worth
nothing in an app that is not pleasant to listen and read in every day.

## 2. Goals and non-goals

Goals:

- Good enough to replace Pocket Casts and a feed reader for daily use.
- Free and open source (MIT), no account, no subscription, no server of
  ours or anyone's.
- A phone and a computer kept in step over the home network.
- Everything leaves as easily as it came: subscriptions as OPML, clips as
  ordinary audio and text files.

Non-goals, for now:

- Syncing away from home (the design leaves room, §8.5).
- Making transcripts on the device. Transcripts a publisher provides are
  used; none are made.
- Video.
- A social network. A shelf or a list can be published as a file (§6.4);
  that is as far as it goes.
- iPhone, until Android and the desktop are good.

## 3. Concepts

- **Feed**: something you follow, by its address. A podcast and a blog are
  both feeds; one feed may carry both words and audio.
- **Entry**: one thing in a feed, an article or an episode.
- **Shelf**: where feeds and kept entries live, and how they are treated
  (§4).
- **Clip**: a piece you cut out and kept (§5).
- **List**: someone's published set of feeds, which you can follow as a
  whole (§6.1).
- **Device**: one install of the app. Your devices are paired with each
  other (§8).

## 4. Shelves

A shelf is a name and a handful of settings. Every feed sits on one shelf.
A single entry can also be put on a shelf by hand, apart from its feed:
the one episode of a news show worth keeping.

Settings a shelf has:

| Setting | Choices |
|---|---|
| When finished | goes away / stays for a while (a number of days, a week unless changed) / stays |
| Order | newest first / oldest first / as arranged by hand |
| Show | everything in one list / each feed, with what is next |
| Starting a finished one | from the beginning / where it stopped |
| Repeat | off / this one / the next of its feed / the shelf |
| Speed, skip back, skip forward | per shelf, so lessons can be slow with a 5 second skip |
| Download | the next *n* of each feed / everything / only when asked (§9.4) |
| Removing downloads | after finishing / *n* days after finishing / never (§9.4) |
| New entries | counted as unread / not counted |
| Pictures in articles | ask each time / show them / leave them out (§9.2) |

**Each feed, with what is next (decided 2026-12-15, from use).** A
shelf of serials read as one list is two hundred episodes of one
followed by two hundred of the next, whatever the order: such feeds
arrive all at once. Shown by feed, the shelf is one pane for each
feed, made as a shelf is on the phone's first screen: its cover
beside as much of what it says of itself as fits, its name on the
lip with how many wait, and along the bottom, marked Next, the one
entry that is next: the one part heard, or else the first not
finished in the shelf's order. Pressing the cover or the lip opens
that feed's own list. The
feed being worked through comes first, then those heard from most
lately. Keep starts this way; News and Study, and a shelf newly
made, are one list.

**Pinning.** Any entry can be pinned. Study is the reason: a lesson is
worked on over days or weeks, and should not have to be found again each
time. A pinned entry:

- comes first on its shelf, ahead of the shelf's order (several pinned
  keep that order among themselves);
- stays when finished, even where finished things go;
- is kept on the device, whatever the shelf's download rule, and is not
  removed while pinned (§9.4).

Unpinned, it goes back to its place and the shelf's rules apply again. A
pin is yours, not the device's: it is a change like any other and reaches
your other devices.

Three shelves are made at first run, as starting points that can be
changed or deleted:

- **News**: newest first, finished goes away, downloads removed after
  finishing.
- **Keep**: finished stays, downloads only when asked and never removed,
  starts from the beginning.
  For music shows and anything returned to.
- **Study**: finished stays, slower speed, short skip back, repeat on,
  the next three lessons of each feed downloaded and never removed.
  Shows how many times each entry has been heard.

For entries on a shelf where finished things stay, the app shows how many
times each has been heard and when last.

Study also wants, in the player: repeat a stretch between two points, and
clip that stretch in one press (§5).

**Open:** whether shelf settings should also apply to articles (a "read
later and keep" shelf against a "skim and clear" shelf) or whether
articles need only *goes away / stays*. Lean: the same shelves, with the
audio-only settings ignored.

### 4.1 Up next

A line of your own, across shelves: the things you mean to hear, in the
order you want them (decided in §9.3, round three). As built, 2026-12-13:

- Anything with sound can be told to *play next* (the front of the line)
  or *play last* (its end), from its page's menu, or from its row with
  the right mouse button or a long press. It is in the line once.
- When something ends, the first in the line plays, whatever shelf it is
  on. **With the line empty the shelf's own rule applies**: stop, play it
  again, or play the next on the shelf. A sleep set to the end of the
  episode stops there all the same.
- Playing something by hand does not throw the line away: it plays, and
  the line carries on after it. Whatever starts playing leaves the line.
- The player says how many are lined up; pressing that opens the line,
  where each can be moved up or down, taken out, or played now. Dragging
  to put in order is not built.
- The line is yours, so it is one thing recorded as a change
  (`line/next`, its keys in order) and reaches your other devices. Two
  devices changing it apart: the later change stands, whole.
- What is lined up is wanted on the device, as if asked for, and is not
  let go while it waits.
- On the phone the player is told what follows, so it goes on down the
  line, or plays the same one again, with the screen off or the app gone
  (§9.2a). When the app is next opened it records what finished meanwhile.
  It is told the first five in the line; the next on a shelf is one step
  only, until the app is awake to say what follows that.

### 4.2 Finding by name (built 2026-12-16)

A feed's page and a shelf's page each have a "find" button beside
their heading. It opens a box; what is typed narrows the list as it is
typed, to the things that have every word, in their title, their
feed's name, or what they say of themselves. Capitals do not matter.

**Everything held is looked through, older and finished too.** On a
shelf where finished things go, or where a feed's history before it
was followed is not shown as new (§9.2), the list hides a good deal.
Looking for something by name is asking for it wherever it is, so
finding ignores what the list hides, and says so under the heading:
"3 found, older and finished too". Each thing found shows as it always
does, finished ones marked finished. This does not change what the
shelf shows the rest of the time: "Done" puts the list back as it was.

Only what this device holds is looked through: what the feed listed
when it was last fetched, and what was kept from before. An episode a
feed has dropped and that was never held here is not found. Nothing is
asked of the network.

A shelf shown by feed (§4) is shown as one list while finding.

**Not built:** finding across every shelf at once; finding within the
words of whole articles.

## 5. Clips

A clip is cut from an entry and then stands alone.

- From an article: the chosen passage, the title, the author, the address
  and the date, and a note.
- From audio: the stretch between two points **as its own audio file**,
  the same details, the place in the episode it came from, the transcript
  of that stretch if the publisher provided one, and a note.

**Decided: a clip holds its own bytes.** A clip recorded only as "episode
X from 12:40 to 13:10" does not survive: many shows insert adverts when
the file is downloaded, so the same episode has different timings on two
devices and on two days, and feeds drop old episodes. The place in the
episode is kept as a convenience for jumping back, and is not relied on.

Clips live in the scrapbook: one list across both kinds, searchable, and
gathered under whatever headings the person makes. An audio clip plays
and repeats like anything else, so a set of clips can itself be a Study
session.

**Decided (2026-12-13), from the mock-ups (`design/screens.html`, part 4):**

- **The scrapbook is one stream**: everything kept, newest first, sound
  and words together. It works from the first clip, before any heading
  has been made.
- **Headings work as tags.** A clip can sit under several, or none. They
  run across the top of the scrapbook and choosing one narrows the
  stream to it. Under a heading, the clips with sound can be played one
  after another, and round again.
- **Two ways to clip what is being heard.** With a stretch repeating,
  *Keep this bit* takes exactly that stretch, with its ends nudged a
  second at a time, a note and headings. Or one press keeps the last 30
  seconds as they are, with nothing to fill in, to be trimmed or noted
  later. The 30 seconds is a starting point and may become a setting.
- **Clipping what is being read**: select the words, and *Keep* is
  offered beside *Copy*. The passage stays marked in the article.
- **A clip opened** is a small player of its own that repeats, with the
  note, its headings and a way back to the place it was cut from. An
  entry lists what was kept from it, and the player's line marks each.

**Decided (2026-12-13): how the audio is cut.** In three steps, so that
keeping a clip is instant and never waits on the cutting:

1. A clip is saved at once as a marker: the entry, the two points, the
   note and headings. It plays from the episode's download.
2. While a clip has no audio of its own, the episode's download is kept
   on this device whatever the shelf's rule says, as for something
   pinned (§9.4).
3. Behind the scenes the stretch is cut into a file of its own: whole
   frames copied without encoding again where the format allows (MP3),
   which is exact to a fraction of a second. Once that is done the clip
   stands alone and the episode may go. For formats that cannot be cut
   this way the clip stays at step 2; decoding and encoding again is
   left for later.

**As built (2026-12-13), on the desktop:**

- A clip is a thing of yours (`clip/<id>`), recorded as changes: where
  it was cut from, with that entry's title and its feed's kept in the
  clip itself, the two points or the passage, the note, the headings and
  when it was made. So it reaches other devices, and it outlives the
  entry leaving its feed. Taking one out is a change too.
- The scrapbook is a row under the shelves. It shows the one stream, the
  headings in use across its top with how many are under each, and "no
  heading" beside them. Under a heading with two or more clips of sound,
  *Play these* plays them one after another and round again. A clip
  played by itself plays over and over.
- In the player, *Keep the last 30 s* is there whenever something plays;
  once a stretch is repeating it gives way to *Keep this bit*, which asks
  for a note and headings and lets each end be moved a second at a time.
- In an article, selecting words brings up *Keep* beside them. What was
  kept is marked in the article whenever it is opened. A passage that
  runs across paragraphs is kept, but may not be found again to mark.
- An entry lists what was kept from it, and the full player's line marks
  each stretch.
- A clip opened shows its note, its headings (pressed or not, with a box
  for a new one) and, for sound, its two ends with a second either way
  on each. Moving an end means its audio is cut again.
- The audio is cut by the work behind the scenes (§9.4), from the
  episode's download, into `downloads/clip-<id>.mp3`. Tried on a real
  episode: stretches of 30 and 42.5 seconds came out at 30.04 and 42.53,
  and both decode with no complaint. A clip's first instant may carry a
  trace of the sound just before it, since frames lean on their
  neighbours.
- Playing a clip records nothing against the episode: not where it
  stopped, and not that it was heard.

Not built: sending a clip's audio to other devices (§7.3; the marker
reaches them, and each cuts its own if it has the episode), sharing a
clip, searching the scrapbook, the transcript of a stretch, cutting
formats other than MP3, and making the quick clip's 30 seconds a setting.

Clips are for the person who made them. Sharing a clip sends the note and
a link to the entry, and the audio only if they choose; the app does not
publish other people's audio anywhere.

## 6. Finding things

No ranking and no catalogue of ours. Four ways in.

Following by address: given a site rather than a feed, the app reads the
page for the feed it names. Where the page names none, it tries the few
places a feed usually is (`feed/`, `rss`, `atom.xml` and the like), beside
the page given and then at the top of the site.

### 6.1 Lists

A list is an OPML file at an address: a set of feeds someone chose. The
difference from every other reader's "import OPML" is that the list is
**followed, not copied**. The app looks again from time to time and
shows what the keeper has added or dropped. The person picks what to
subscribe to from it; nothing is subscribed without being asked.

Lists can point to other lists, so a directory of directories works.

A few well-kept lists are offered at first run so the app is not empty.
Which ones is an editorial choice of ours, so it is shown as exactly
that: a short starting set, removable, with others added by address.

**Checked 2026-12-13**, by fetching:

- ooh.directory, a hand-kept directory of blogs, gives each of its
  categories as an OPML file with no key. Arts gave 15 feeds and
  Technology 92, each a real feed address. This works as a list to follow
  today, with nothing asked of its keeper.
- blogroll.org, theindex.fyi and blogroll.club show their lists as pages
  only; no OPML was found on their front pages. Following those would
  mean reading the page for links, or asking their keepers.
- lists.opml.org did not answer.
- No hand-kept list of podcasts published as OPML has been found yet.

**The open index (direction agreed 2026-12-13; details open).** We keep
a catalogue of curated lists only, never of every feed. It is a small
set of OPML files in a public repository, served as plain files from a
page host, and followed by the app like any other list.

- The top file names lists. Each is one of two kinds: a pointer to a
  list its keeper publishes at their own address (ooh.directory's
  subjects already are), or a list kept as a file in the repository
  itself, for a keeper with nowhere of their own to put one.
- Changes are proposed in public against those files and looked over
  before they go in. A keeper can be made the one who approves changes
  to their own file.
- Keepers of directories that are pages only are to be asked to publish
  OPML. Podcast hosts may be asked to publish the shows they host as a
  list. None has been asked yet.
- The app fetches the top file and then only the lists a person opens,
  and keeps what it fetched, so a name can be looked for there with no
  connection and nobody asked.
- It is one removable list among a person's own, and its address can be
  changed, so a copy kept elsewhere works the same.

The address is the page host's own to begin with, and is to move to a
domain of the project's keeper, so the index can change host without
every copy of the app changing. The keeper contacts list keepers by hand
once the starting set is settled.

**Reading lists kept in the index (decided 2026-12-14).** A new person
who wants to read needs names they know, with no connection, so the
index carries its own lists of sites beside the podcast ones: fifteen
subjects, 88 feeds to begin with, each a feed the site publishes itself
and each asked once to see that it answers. The large newsrooms are one
short list. Beside them are smaller, reader-funded ones (Middle East
Eye, Zeteo, Double Down News, Novara Media, Declassified UK and
others), investigations, and newsrooms in the places they report on.
The keeper's view: the large outlets have reach enough already, so the
few named are all the weight the other way that is wanted, and the
index's work is to make the small ones as easy to find. A site whose
pieces are mostly for payers is left out; one where some are says so
in its line. ooh.directory's lists stay, below these, for more blogs.

**What exists to start from (fetched 2026-12-13).**

- Blogs are well served. ooh.directory has 12 top subjects, each an
  OPML file (645 feeds in those files; Personal 371, Technology 92), and
  about 67 narrower subjects under them. Kagi's Small Web publishes one
  OPML file of 46,523 personal sites: real, but 7 MB and unsorted, so
  not a list to offer as it stands.
- Podcasts are not. No hand-kept podcast list by subject was found as
  OPML. What was found: people's own subscription files on GitHub; two
  "awesome podcasts" pages there, written as text, mostly about
  software, last touched in 2022 and 2023 and with no licence stated;
  and recommendation newsletters (NPR Pod Club, EarBuds, Great Pods,
  Find That Pod, Hodgepod), which choose by hand but publish letters,
  not lists.
- Tuvix, another reader, offers four small OPML files of news sites.
  They are big newspapers, not a person's choice.

So the podcast lists by subject have to be made: asked of the people who
already choose by hand, or begun in the index and handed on. The usual
podcast subjects, for the set to cover, are about nineteen: arts,
business, comedy, education, fiction, government, history, health, kids
and family, leisure, music, news, religion, science, society and
culture, sport, technology, true crime, television and film; with
languages added, since study is a first use.

Open: who looks over proposals; who keeps each starting podcast list. 

**As built (2026-12-14).** Lists can be followed, opened and looked in.

- A list is read from OPML: an outline with `xmlUrl` is a feed; one of
  type `include`, or whose `url` ends in `.opml`, is another list; one
  with neither is a heading for what is inside it. A list named by a
  path alone is found beside the list that names it. Only web addresses
  are kept. A file naming more than 2,000 things is cut there and says
  how many it left out: that is a catalogue, not somebody's choice.
- That a list is followed is yours (`list/<id>`: `address`, `deleted`,
  `looked`) and reaches your other devices. What it named when fetched
  is kept beside it on each device and never synced.
- Opening a list fetches it if it is not kept, or is more than six
  hours old; followed lists are looked at again daily. A list that
  cannot be reached is shown as it was last kept, and says so.
- What a keeper added since you last looked is marked on the list, and
  counted beside it in Discover; what they dropped is shown as dropped. What a
  list held when first fetched is not news.
- Nothing on a list is followed until asked, and the shelf is chosen on
  the list's page. Stopping following a list leaves what was followed
  from it.
- A name typed into Discover is looked for in what you follow and in every
  list kept on the device, opened or followed. Nobody is asked. An
  address is followed as before.
- The open index is offered in Discover until it is followed.
  Its address is built in and not yet real; `FOOLSCAP_INDEX` names a
  copy to try. A first copy is in `index/` (see its README).
- The app carries the copy of the index it was built with. When the
  index cannot be reached and nothing of it is kept yet, that copy is
  shown, and says it is the copy that came with the app. So the lists
  can be opened on a first run with no connection, and before the index
  is published at all. Lists kept by others are not carried.

Not built: playing a thing before following; what
your feeds recommend (§6.2); bringing feeds in with sorting; the first
screen offering lists. The command line does not know lists yet.

**Networks and publishers (checked 2026-12-14, by fetching).** Asked
whether those who make many shows publish a list of them that could be
followed as it stands:

- Only the BBC does: `podcasts.files.bbci.co.uk/podcasts.opml`, an OPML
  file naming 853 feeds, dated the day it was fetched. It can be
  followed as a list today, and could be pointed to from the index.
- Feed addresses can be read from one page or one answer, with no key,
  at Sveriges Radio (349, from its open programme listing), CBC (147)
  and Deutschlandfunk (89). A list keeper could turn each into a list
  with a few lines of script.
- A page of shows plus a pattern, or one more fetch per show, gives the
  feeds at Relay (about 50), The Incomparable (59), Maximum Fun (76),
  Radiotopia from PRX (48), TWiT (15) and Radio France. Goalhanger's
  site names only Apple's pages for its 13 shows; Apple's lookup, which
  wants no key, gives each feed.
- Nothing to read: Acast and the other hosting companies (Buzzsprout,
  Transistor, Captivate, Podbean, Simplecast, Megaphone, Spotify) keep
  no public catalogue of what they host. Libsyn has a directory, by
  subject, not by publisher.
- NPR, the Guardian and Wondery refused the plain request outright, the
  Guardian even for a feed. Not known whether they would answer the app.
- No feed fetched from any of these carries a podroll or names its
  publisher (§6.2). One small publisher feed was found in the wild.

So a network is best treated as one more list in the index, kept by
whoever cares to keep it, and best of all by the network itself: the
ask is one small file. The BBC shows it can be done.

### 6.2 What your feeds recommend

Blogs publish blogrolls and podcasts can publish a podroll: the feeds
they recommend. Foolscap reads these from the feeds already followed and
shows "recommended by things you follow", with who recommended each. One
step out only. This is word of mouth, and the only ordering is how many
of your own feeds point at something.

**Checked 2026-12-13:** the podroll is real and in use. The Podnews feed
carries one naming three other feeds by address. Four other feeds looked
at, the BBC's among them, carry none.

**Not checked:** how many feeds carry either. The suspicion is few
today. It costs little to read them, and an app that shows them gives
publishers a reason to add them.

### 6.3 An address, or a search

- Paste the address of a site or a feed; the app finds the feed.
- Search by name. This needs somebody's index, and there is no way round
  that. It is a lookup, not a feed: results are shown as found, and
  nothing is ever suggested from it unasked.

**No keys (2026-12-13).** There is no server, so there is nowhere to
keep a secret; anything built into an open app can be read out of it. So
nothing here may depend on a key of ours. Asked a plain question with no
key that day: Apple's podcast search, fyyd and gpodder.net answered;
Podcast Index refused (it wants a key and a signed request). gpodder's
answer gave an address the feed had long since left. So search by name
can be had with no key and nothing of ours in between, from Apple or
fyyd; Podcast Index only for a person who has a key of their own.

**Decided 2026-12-14: Apple's catalogue, asked only when you say.** A
name is looked for on the device first, and nobody is asked. Under what
that finds, the person may ask Apple's podcast catalogue: once, or
always from now on (a setting of this device, which can be turned off
again where the answers are shown). Asking sends Apple the words typed,
and the device's address on the internet as any request does; nothing
else. Answers say they came from Apple. Nothing is suggested from a catalogue
unasked.

**A second catalogue: fyyd (2026-12-14).** So that finding by name does
not hang on one company, fyyd, an independent podcast directory kept in
Germany, is offered beside Apple in just the same way: once or always,
its answers under its own name, showing only what is not shown already.
Others looked at: Spotify's search wants a secret key and gives no feed
addresses, so it cannot be used at all; Podcast Index wants a key;
gpodder.net answered with addresses long out of date. Nothing else was
found that answers a plain question.

**A look before following (built 2026-12-14).** The name of anything a
list or a catalogue names opens a page about it: its picture, who makes
it, what it says of itself, the latest eight things in its feed, and
Follow with the shelf to put it on. The feed is fetched to show this,
which tells its site as following would; nothing is kept. It cannot be
played from there yet.

**Back to what was found (2026-12-15, from use).** Stepping back from
a look at one thing shows the page it was opened from as it was left:
what a catalogue answered is still there, at the same place, and
nobody is asked again. A page with its own way back, one step, does
not also show the pane's. The shelf chosen on Discover's front,
which comes before the box so that the button to go is last, is the
one offered on every page something can be followed from; changing
it on one changes it on the front as well.

Still proposed, not decided (`design/screens.html`, part 10): playing
one thing before following; bringing feeds in from another app sorted
onto shelves.

There is no catalogue for blogs and news sites that answers without a
key; those are found by address.

**A link from somewhere else (decided 2026-12-14).** Foolscap is a
place a feed's link can be opened. On a phone it is offered for links
that begin `feed:`, `podcast:`, `pcast:`, `itpc:` and `rss:`, for web
links whose content says it is a feed or a list, and in the Share
sheet for any text with an address in it, which is the dependable way
out of a browser: browsers mostly keep ordinary web links to
themselves. On the desktop the app takes an address as its first word
on the command line, and one already running is handed it; telling
the desktop itself that Foolscap opens such links waits for the app
being packaged. However it arrives, the address is put in Discover's
box and looked at as any other is (§6.3, "A look before following"):
nothing is followed by opening a link. A list's address opens the
list.

**How the catalogues are offered (changed 2026-12-14, from use).** Not
a row of four buttons. Each catalogue is a card: who it is in a few
words, one button, "Ask", and under a rule the standing choice as a
switch, "Ask every time I look for a name".

### 6.4 Giving back

Any shelf can be saved as an OPML list, in the form §6.1 follows, to put
on a site of one's own. That is the whole of the social side for now.

**As built (2026-12-14).** A shelf's settings have "Share as a list": it
asks what the list is called and, if the person cares to say, who keeps
it, and saves one file naming the shelf's feeds, each with its site and
a sentence of what it says about itself. Nothing about what was heard or
kept goes in it. The app says plainly that it cannot hold the file:
putting it somewhere with an address is the person's to do, and it is
saved again when the shelf changes. Saved from the window it goes to
Downloads. Not checked on a phone.

### 6.5 Discover

Decided 2026-12-14, after the first working copy was tried. Finding
things is a place, not a box that pops up: **Discover** sits in the side
menu beside the Scrapbook, and on a phone's first screen. It replaces
the Follow button, since following is only one of the things done
there.

- Discover fills the window to the right of the side menu, in the app's
  usual two parts: the ways in on the left, what one of them opened on
  the right. On a phone each is a screen of its own, and the phone's
  way back goes up one list at a time.
- The ways in have equal weight, each a card of the same kind: a name
  to look for, an address to follow, and lists to browse (yours, the
  open index, and a list by its address). None is the main one.
- No dialogs. A list, and what a name found, each open as a page.
- A list's page and what a name found show each thing's own picture: a
  podcast's cover, a site's icon. A list may name a picture for each
  thing (`imageUrl` on the outline, as the open index does); without
  one the site's icon is used. A picture is fetched only for a row that
  is on screen, from wherever it is kept, and then kept on the device.
  This tells that host, once, as visiting would. Initials stand in
  until it comes, or if it never does.

**As built (2026-12-14).** All of the above. A list that names other
lists opens them in the same place, with the way up shown above its
name. What a keeper added is counted on the list's row in Discover
rather than set out there.

## 7. Data

### 7.1 What is stored

Two kinds, treated differently:

- **Yours**: subscriptions, shelves, what has been read and heard, where
  playback stopped, clips, notes, followed lists. Small, precious, synced.
- **Fetched**: feed contents, article text, downloaded episodes, artwork.
  Large, replaceable, never synced; each device fetches its own.

### 7.2 Changes

As in Top Drawer (its SPEC §4.2, §4.3): devices never send each other
"the current state". Each records the changes it made as numbered ops,
and any two devices holding the same ops compute the same state.

```
Op {
  device  : DeviceId
  seq     : uint      // this device's counter, gap-free
  lamport : uint      // 1 + highest seen anywhere
  wall    : timestamp // display only
  body    : ...
}
```

**As built.** Every thing (a shelf, a feed, an entry) is a set of named
fields, and there are two kinds of change:

- `Set { thing, field, value }`: set one field. The write with the
  highest `(lamport, device)` wins, silently. Following a feed, moving it
  to a shelf, a shelf's speed, where playback stopped, and putting an
  entry on a shelf by hand are all this. Removing is setting `deleted`.
- `Heard { entry }`: one each time an entry is finished. The count shown
  in §4 is the number of these, so two devices never disagree about it.
  It also marks the entry finished. Marking as new again is a `Set`, and
  leaves the count alone.

Where playback stopped is to be written on pause, on closing, and every
minute or so while playing, not continuously.

Differences from Top Drawer, all simplifications:

- No conflict display. Two devices setting a shelf's speed differently is
  not worth a question; the later one wins.
- No signatures on ops. Every device belongs to one person and holds the
  same key (§8.2).

Points that came out of building it:

- **A feed's id is made from its address**, so two devices that each
  follow the same address hold one feed, not two. **Open:** feeds that
  move address.
- **An entry is known by its feed and the entry's own id from the feed.**
  **Open:** feeds whose ids are missing or change.
- **The three starter shelves are not recorded as changes.** They exist
  on every device under fixed ids, and only what someone alters is
  recorded. Otherwise a second device's first run would arrive as a set
  of writes able to undo an alteration made on the first.
- **An entry put on a shelf by hand carries its details with it** (title,
  audio address, length), so it survives its feed dropping it and shows
  on a device that never fetched it.

### 7.3 Clip bytes

A clip's audio is a blob, named by its hash, referred to by the clip's
ops and sent separately from them (§8.3).

## 8. Keeping devices in step

### 8.1 Why the network, when Top Drawer refused it

Top Drawer's SPEC §9.2 records why it does not sync over the home
network. Its two deciding reasons do not hold here. Foolscap must have
the internet permission anyway, to fetch feeds. And the usual case is one
person with a phone in hand and a computer that is on, not a household
that is never all in the app at once. That section's closing note
expects exactly this.

### 8.2 Pairing (built 2026-12-15)

One device shows a code; another reads it. The code holds a fresh
32-byte key, the address of the device showing it on the network, its
port, and its name. From then on both hold the key, and everything sent
between them is encrypted and authenticated with it. Further devices
are added the same way from any device that can show the code: all of
one person's devices hold the one key.

**The code is a link**, `foolscap://pair?…`, drawn as a QR code.

- **A phone scans it in the app**: "Scan the code", under Your
  devices. The phone asks leave to use the camera the first time, and
  the camera is used for nothing else. The reading is done on the
  phone by ZXing, which is open; no picture leaves it. (First built to
  be read by the phone's own camera app, with no permission asked. In
  use, 2026-12-16, that was not where anyone looked for it, and camera
  apps do not all open a link that is not a web address. The link is
  still taken if a camera app does hand it over.)
- **Another computer has it pasted in**, as a line of text, under "I
  have a code from another device".

**Nothing is joined without a yes.** A code that arrives from the
camera opens a page naming the device and asking; joining puts two
sets of things together and cannot be taken back, and a code could be
shown by anyone. The page says to accept only a code from a device of
one's own.

**Nothing is kept unless they meet.** Joining meets the other device
there and then. If it cannot be reached the key is not kept, nothing
is changed, and the message says what to check. A code is read as
untrusted: its addresses must be addresses, its key a key.

**Only a device that can listen shows a code**, which is a computer
(§8.3). A phone asked to show one says why not and what to do.

**Removing a device (2026-12-16).** Each device in "Your devices" has
a Remove beside it; there is no separate "stop" for the whole thing.

- Removed on the device that calls it (the computer, removed on the
  phone): it is no longer called. If it was the only one, the phone
  forgets the key as well.
- Removed on the device it calls (the phone, removed on the
  computer): the computer turns it away from then on and tells it why,
  so the phone shows "It was removed on …" and not a puzzle.
- **Back in by a new code.** A code carries an invitation, a random
  word made when the code is first shown. A device presents the
  invitation it joined by each time it calls. Removing a device spends
  the invitation, so the next code shown carries a new one; a removed
  device that scans it is let back in.

What is on each device stays on it. Removing is not a lock against a
device that is lost: it still holds the key, and could be made to lie
about who it is. **Not built:** a new key for everyone.

Encryption is kept even on a home network: what someone follows and
listens to says a good deal about them.

### 8.3 A meeting (built 2026-12-15)

**The computer listens; the phone calls.** A phone app cannot listen
when it is not on the screen, so it is never asked to. The phone calls
the devices it joined when the app is opened, within a quarter of a
minute of anything being changed on it, every two minutes while it is
open, and each time it wakes with the app closed (§9.4). "Sync now",
beside a device, calls it there and then. They swap:

1. Each says what it holds: its highest `seq` for every device.
2. Each sends the ops the other lacks.

Nothing is remembered about what was sent before; the first step makes
that unnecessary, and a meeting cut short is simply repeated. What
arrives is checked as a backup is (§8.6) before any is taken. A feed
followed on one device is fetched on the other by its own next look.

Two computers work the same way: the one that read the other's code
calls. Two phones cannot meet directly and catch up through a computer.

**On the wire.** The caller opens with the name of the key, which is a
hash of it and gives nothing away, and 16 random bytes; the listener
answers with 16 of its own. A device that does not name the key is
told nothing. Every message after that is sealed (ChaCha20-Poly1305)
with a key made for that meeting alone from the shared key and both
sets of random bytes, so a meeting recorded and played back fits no
later one. A caller that names the key but does not hold it cannot
make a message that opens, and is told nothing and given nothing.

A computer listens only once it holds a key: until then there is
nobody it would answer.

What is changed on the computer reaches the phone at the phone's next
call, since the computer cannot call it: within two minutes while the
phone's app is open, otherwise when it next is. So a computer's row
for a phone has no "Sync now", and says that the phone syncs whenever
Foolscap is open on it.

**The words.** The page says "sync": "Sync now", "synced 5 minutes
ago". "Meet" was this document's word for it and meant nothing to the
person using it (2026-12-16, from use).

**Not built:** the computer staying in the tray with its window
closed; clip audio (step 3 of the first design); a meeting begun by
the computer when it has something new.

### 8.4 When they cannot find each other (built 2026-12-15)

Fedora refuses incoming connections by default, Windows asks a firewall
question, and guest networks hide devices from each other. So:

- The phone remembers where the computer last was and tries there
  first.
- If it is not there, the phone asks the network: one small question
  that names the key, sent to everything on the wi-fi, which only a
  device holding that key answers. No service is announced to the
  network at large.
- The page that shows the code gives, on Linux, the exact firewall
  command to let Foolscap through.
- "Your devices" always shows when each device was last met, and what
  stood in the way if the last try failed.

**Leave to reach the wi-fi (2026-12-16, from use).** From Android 17 a
phone turns an app away from everything on its own network until the
person allows it, and does so silently: the first pairing on a real
phone failed with the computer listening and the firewall open.
Foolscap now asks for that leave when a code is accepted and before a
meeting asked for by hand; refused, it says so and where in the
phone's settings to allow it. Fetching feeds from the internet needs
no such leave and is not affected.

**Fedora's firewall** was wrongly expected to be in the way: Fedora
Workstation lets through the ports Foolscap uses. The command is still
shown, for systems that do not.

**Not built:** checking from the page that shows the code whether the
computer can in fact be reached; the same help for Windows and macOS.

### 8.5 Room left for later

What is swapped in §8.3 can equally be written to a file. That gives,
without changing the design: passing a file by message as Top Drawer
does, or a shared folder kept by something else. The first of these is
the backup of §8.6; a shared folder is not built.

### 8.6 Backup, import and export (built 2026-12-15)

One page, under More: "Backup, import and export". Foolscap holds
what is yours on the device and nowhere else, so the way to keep it
safe and the way to take it elsewhere are the app's to give.

**A backup** is one file holding everything that is yours (§7.1): what
is followed, shelves and their settings, what was heard and read and
how often, where playing stopped, clips, lists, the line of what is
next. It is the changes themselves (§7.2), every one this device holds,
its own and other devices'. It is plain JSON and is not encrypted:
where it is kept is the person's to choose, and they are told to keep
it somewhere other than this device.

Not in it: anything fetched (downloads, articles, covers, a clip's
audio), which is fetched or cut again; and this device's own settings
(how often to look, mobile data), which are about the device.

**Bringing a backup in** is the same act as meeting another device
(§8.3) with the file standing for the device. Changes not held are
added; those held are passed over. So:

- it adds to what is here and takes nothing away;
- doing it twice does nothing the second time;
- on a new device it gives what was there, which is how to move;
- a file carried between two devices and brought in on each keeps them
  in step, slowly, with no network.

It is not a way back to an earlier day. A feed stopped being followed
after the backup was made stays that way: stopping was a later change,
and later changes win. Nobody is asked "replace everything?", because
that question is where people lose things.

**A backup is untrusted.** It is a file, and may have come from
anywhere. It is checked whole before any of it is taken: that it says
it is a Foolscap backup, of a form this app knows, with every change
well formed and every number one a Foolscap would write. One fault and
none of it is brought in, and the message says so. What it holds then
goes through the same doors as everything else: a feed's address is
fetched like any other, and nothing in it is shown as HTML.

**Other apps: OPML.** "Save what I follow" writes the feeds, grouped by
shelf, as OPML, which most podcast apps and feed readers read. "Bring
feeds in from another app" reads one; the feeds go on the shelf being
looked at, or News. Shelves' settings and what was heard are not in
OPML: it has no place for them.

**One door in.** Either kind of file can be given to either "bring in"
button. The app tells them apart by what is in them, so nobody has to
know which they have.

**Where a file goes.** On a computer, into Downloads, and the message
says where. On a phone the phone's own "save to" screen is shown, so
it can go to the phone, a card, or a drive the person already uses.
Foolscap is given no access to files beyond the one saved or chosen.

**The command line:** `foolscap backup -o FILE`, `foolscap restore
FILE`, beside `import` and `export`.

**Not built:** a backup made by itself on a day of the week; a
password on the file; clips' audio inside it.

## 9. Platform

**Decided: Tauri with a Rust core, as Top Drawer.** The same shape:
`core` (feeds, shelves, ops, merge, sync; no interface), a CLI on top of
it for testing, and `app` (the Tauri wrapper and a plain interface).

Considered: Flutter, whose background audio support is mature and would
make §9.1 easier. Against it: a second language and toolchain, a weaker
Linux desktop, and the loss of a Rust core shared in kind with Top
Drawer. Tauri stands unless the spike in §9.1 fails.

### 9.1 The risk: playing in the background on Android

Sound played by the app's web page stops soon after the app leaves the
screen. A player must keep going with the screen off, show controls on
the lock screen, and answer headphone and car buttons. On Android that
means a native media service (Media3) written in Kotlin as a Tauri
plugin, with the interface telling it what to play and being told where
it has got to.

This was the first thing built, alone, as Top Drawer's file-passing spike
was (`spike/`, with its results in `spike/README.md`).

**Result, 2026-12-13: it works on the emulator; a real phone has not been
tried.** Checked by command on Android 16: playing from a real feed with
the app in the background, the screen off and the device dozing; pause,
play and skips with the screen off; speed; repeating a stretch; pausing
for a phone call and resuming after; a notification with controls.
Nobody has listened to it.

**Decided: the player runs in its own process.** When the app is swiped
away, Tauri's shutdown brings the app's process down, and a player in the
same process stops mid-episode. In a process of its own it carries on,
and the interface finds it still playing when the app is opened again.

What that costs: the player's process cannot call the Rust core. Where
playback stopped and that an episode finished are things the core must
record (§7.2), and they will often happen while the app is closed.
**Open:** the player keeps a small list of its own and hands it over when
the app is next open, or the core is made loadable in the player's
process. The same question covers what plays next when an episode ends
with the app closed.

To pass on a real phone: it sounds right, an hour's playback with the
screen off, pause and skip from the lock screen and from headphones,
speed change without the pitch rising, repeat of a stretch, and resuming
after a phone call. The full list is in `spike/README.md`.

On a computer the web page's own audio is used. **Not checked:** speed
without pitch change and media keys on Linux.

### 9.2 The desktop app as built

Four layers, as Top Drawer: `core`; `shell` (what the app does short of
drawing it: one entry point taking a command name and JSON); `app/ui` (a
plain HTML, CSS and JavaScript interface with no build step); and
`app/src-tauri` (the window). The same interface runs in a browser against
a development bridge (`shell/examples/bridge.rs`), which is how the screen
tests drive it.

What it does: shelves and their feeds down the side with a count of what
is new; the list by the shelf's rules; a reading pane; a player along the
bottom. Follow by address, fetch, move a feed, stop following, make and
change shelves, keep one entry on another shelf, OPML in and out. A narrow
window shows one pane at a time.

Decisions made in building it:

- **A feed's history is not new.** When a feed is first followed, its
  newest three entries count as new and the rest are its history. On a
  shelf where finished things go, history is out of the way with the
  finished ones ("Show older and finished"); on a shelf where things stay
  it is all on show. Starting an old entry, or keeping it, brings it into
  view. Where the line falls is recorded as a change, so devices agree.
  (Was open question 9.)
- **An article is finished by being opened**, on a shelf where finished
  things go. It stays in the list, greyed, until the list is next loaded.
  On a shelf where things stay it is finished only when marked so.
  An article already finished, opened again from a list, is read once
  more and counted so, on any shelf (from use, 2026-12-15: it stayed at
  "read once"). Drawing it again while it is open counts nothing.
  Since opening it is itself a reading, its page says when it was last
  read before this one, not "today" every time.
- **An episode is finished when it plays to its end.** What happens next
  is the shelf's "when one ends": stop, play it again, play the next of
  its feed, or play the next on the shelf.
  **The next of its feed** (2026-12-29, asked for in use) is the one
  that comes after it among its own feed's episodes, in the shelf's
  order, passing over what the shelf has let go: a shelf of several
  podcasts then stays with the one being heard. Where the feed has no
  more, playing stops. The shell works it out (`after`), not the page
  from the list on show, so it holds whatever is on the screen; a
  phone's player is told the next five ahead of time and goes through
  them with the app closed.
- **A web page that plays an episode is not its sound** (2026-12-30,
  from use: a podcast that would not play). Some feeds name, inside an
  episode's sound, a page that plays it (`<media:player>`), and that
  page's address had been kept as the sound's; each episode was then
  "downloaded" as the page. Three things follow. Such players are taken
  out of a feed before it is read. A download that the site says is a
  web page is refused, and said so, whatever the feed called it. And a
  store is put right by itself: it notes which way of reading feeds last
  read it, and when that has changed every feed is read afresh, once;
  and each time the app runs, any download that is a web page is removed
  and so fetched again.
- **The speed control in the player sets the shelf's speed.** There is no
  separate speed for the moment.
- **Where playback stopped** is recorded on pause, on closing, and once a
  minute while playing.
- **A feed's HTML is never trusted.** The shell strips everything that
  could act (scripts, styles, frames, forms, event handlers) before the
  interface sees it, the page's own policy forbids scripts from anywhere
  but the app, and links open in the person's browser, never in the app.
- **Pictures are held back until asked for.** Pictures in an article are
  fetched from their own sites, which tells those sites the article was
  opened. Each shelf has a setting for them: ask each time (how every
  shelf starts), show them, or leave them out. When it asks, a line above
  the article says how many there are and why it is asking, with three
  answers: show these, always on this shelf, never on this shelf. The
  last two change the shelf's setting. Where they are left out, a quiet
  line still offers them for that one article. Nothing is fetched before
  the answer.
- The player on a computer is the page's own. **Not checked in the app's
  window:** that it plays, speed without the pitch changing, and media
  keys. (It plays in the screen tests, which use a different browser.)

Not built: arranging by hand, clips, lists,
search, pairing, a tray icon.

- **The app's name to the computer and the phone is
  `uk.co.tinpot.foolscap`** (2026-12-23; it was `dev.foolscap.app`). Such
  a name reads as a web address turned about, and says whose the app is,
  so it is under a domain its maker owns. A shop fixes the name at the
  first upload and never lets it change, so it was changed before then.
  On a computer the app's folder is named after it: at its first start
  under the new name the app moves the old folder to the new name, with
  everything in it, and does nothing if the new folder has anything in
  it already. On a phone a new name is a new app, beside the old one and
  empty: make a backup in the old one and bring it into the new (§8.6),
  then remove the old.

### 9.2a The Android app, first stage (2026-12-13)

The same app, core and interface, built for Android with Tauri. The
Android project is `app/src-tauri/gen/android`; the one file of ours in
it is `MainActivity.kt`. Build as the spike's README says, from `app/`.

Tried on the emulator (Android 16) by driving the page, with real feeds:

| Check | Result |
|---|---|
| Starts, makes its store, shows the first screen clear of the phone's bars | yes |
| Follows three real feeds; covers arrive | yes |
| A shelf, a feed's page, an entry, the full player | drawn as in the test browser |
| Plays an episode from the network | yes |
| Study downloads its next three; one plays from the device at 0.8× | yes |
| Keep the last 30 s, and its audio cut behind the scenes | yes |
| The phone's way back: out of the player, the entry, the list, the menu, a dialog | yes, one step each |
| Back from the first screen | the app goes behind the others and plays on |

Two things Android needed:

- **The phone's bars.** The app is drawn under the status bar and the
  gesture bar. The page keeps clear of them; this phone's web view does
  not yet tell a page how deep they are, so `MainActivity` does.
- **The way back.** The page keeps the window's history in step with its
  screens, and `MainActivity` puts the phone's back button to the page
  (`foolscapBack`). From the first screen the app is put behind the
  others, not closed: closing a Tauri app brings its process down (§9.1).

**The player** is the spike's (§9.1), brought in the same day: a media
service in a process of its own (`PlaybackService.kt`), asked through
`PlayerPlugin.kt`. On the phone the page plays nothing itself.
`app/ui/phone-audio.js` makes the service look like the page's own audio
element, so the rest of the interface is the same code on both.

- A downloaded episode or clip is played from its file, not through the
  app's file server, so it plays on when the app has gone.
- Repeating a stretch and the sleep timer are done by the service, which
  keeps time when the page is not being run. Clips played in turn are
  still moved on by the page.
- Skip amounts are the shelf's. Next and previous from headphones or a
  car skip forward and back.
- **What was heard gets back to the core like this.** While the app is
  open the page records it, as on the desktop. The service also writes
  where it has got to in a small file every five seconds and whenever
  playing stops. When the app is next opened it reads that file once,
  records the place (and that the episode finished, if it did), and if
  the service is still on something, shows it as playing.
- What follows an episode's end is the page's to decide, and it tells
  the service ahead of time (§4.1), so that it happens with the app gone.

Tried on the emulator, by command, reading what the system reports.
Nobody listened: the emulator has no sound.

| Check | Result |
|---|---|
| Plays from the network; the notification shows title, feed and the episode's picture | yes |
| Pause, play and next from outside the app; the page follows | yes |
| A downloaded lesson plays from its file at 0.8× | yes |
| Repeat a stretch of three seconds, screen off | stayed inside it over six samples |
| Sleep after four seconds | paused |
| The app's process ended mid-episode | played on; 7 seconds later 7 seconds further |
| Paused from outside with the app gone, app opened | shown at the right place, and the place recorded |
| Two lessons lined up; the one playing ends with the app open | went on to the first in the line; the page followed, and marked the one that ended as heard |
| The next ends with the app's process ended | went on to the last in the line; on opening, the app recorded the one finished meanwhile and emptied the line |
| Study, nothing lined up, the app's process ended | played the same lesson again; on opening, heard once more |

**Not done:** anything on a real phone, above all listening (§9.1's
list); swiping the app away by hand (its process was ended by command
instead); a release build and signing; fetching and downloading while the
app is closed; what plays next with the app gone; the name and icon on
the home screen checked by eye. Plain `http` is allowed throughout, since
feeds use it and so does the app's own file server.

**Where playing got to is asked for, not guessed (2026-12-15, from
use).** Between hearings from the phone's player the page works out
where playing is from the time gone by. With the app out of sight the
page is not run, and an hour later that sum put a stopped episode at
its end: it was recorded as heard through, and next began again from
the beginning. The sum is now trusted for a quarter of a minute and
no longer; the player is asked before a place is recorded, and as
soon as the app is looked at again; and if it does not answer while
the page believes it is playing, nothing is recorded.

**The link to the player is remade when it dies (2026-12-16, from
use).** The page talks to the player through a link made when the app
starts. Left alone for some hours, the phone stops the player's
process; the link was then dead, everything asked through it was
dropped without a word, and nothing would play until the app was shut
and started again. Seen at night, when earbuds were put in long after
the last thing was played. Now a dead link is noticed, both when it
dies and before anything is asked; it is made again, which starts the
player, and then what was asked is done. A player started afresh holds
nothing, so the page gives it again what was playing, from where it
had got to, when play is next pressed. **Not confirmed on the phone:**
the cause was found by reading the code, not by catching it happening.

**Under the sleep button** in the full player there is room for a word
or a time, not a sentence: "At end" ("Next", "2 more"), or the time left. The choice
itself still says "Stops at the end" (2026-12-16, from use: the
sentence ran into the buttons beside it).

### 9.2b In the car (Android Auto, built 2026-12-15)

A car's screen shows Foolscap among its players, and something can be
chosen there without touching the phone. Nothing is drawn by Foolscap:
the car draws what it is given, as it does for every player, so that it
is safe to use at a glance.

**What is offered.** Three things at the top, and no more:

- **Next:** what is lined up, then anything left part way, then each
  feed's next. The same thing the app's front page says is next.
- **Shelves:** each shelf that has something to hear, then its feeds
  with their covers, then up to 25 of a feed's episodes in the shelf's
  own order, those that wait first.
- **On this phone:** what is downloaded, for a road with no signal.

Only what has audio is offered. Articles are not: nobody should read at
the wheel, and reading aloud is not built.

**Choosing.** What is chosen plays from where it was left, at its
shelf's speed and with its shelf's skips. What follows it in the list
it was chosen from plays after it, so nobody has to choose again while
driving. The car's own next and previous buttons skip on and back by
the shelf's amounts, as headphone buttons do. Asked for by voice with
no name ("play Foolscap"), what is first under Next plays; with a name,
the first thing whose title or feed has those words.

**How.** The phone's player (§9.1) is the thing a car talks to, and it
runs apart from the app. So that it can answer whether or not the app
is open, the app writes down what a car is to be shown whenever that
changes: `car.json` beside the store, and each feed's cover in `car/`.
These are made from the store and can always be made again; they are
not synced. The player reads them and makes no changes to the store
itself. What it finishes, and where a thing had got to when another
was chosen in its place, it notes for the app (as §9.2a), which
records them when it is next opened. If the app is open at the time it
is told at once and shows what is playing.

**First tried in a real car, 2026-12-31, and it did not work.** The car
showed the app and played what was in hand, but its screen hung on the
lists until it gave up; and on the way back nothing played. Two faults:

- The player let a car in to play and not to look. Its lists are asked
  for with the library's commands, and only the session's were granted,
  so a car was refused before it asked for anything. Both are granted
  now.
- Asked to play with nothing in hand, as a car does when it is started
  and this was the last thing heard in it, the player had no answer. It
  now plays what is first under Next, from where it was left, and what
  follows it there after it.

So that this need not wait for a car, a development build can ask the
player what a car would and write the answers to the phone's log
(`CarCheck.kt`: `adb shell am start -n uk.co.tinpot.foolscap/.MainActivity
--ez car-check true`, then `adb logcat -s FoolscapCar`; with `--ez
car-play true` it presses play too). Before the first fault was mended
it said the player refused; after, it listed Next, the shelves, a feed
and what is on the phone. With the second mended it showed the first
under Next taken in hand at the place it was left. Whether sound then
comes was not seen: the phone's screen was off, and Android does not
let an app begin to sound from there by itself. A car is let.

**Not done:** tried in a real car since these were mended, or in the
test head unit. Until the
app comes from an app shop, Android Auto shows it only with "Unknown
sources" switched on in Android Auto's developer settings. Searching
from the car's screen. Marking a thing finished, changing speed, or
repeating a stretch from the car. Cars that run Android themselves
(Android Automotive) need a build of their own.

### 9.3 Look and feel

The first desktop app was styled to prove it worked. It is usable and does
not look finished. Before it is restyled, three looks are mocked up in
`design/` (open `design/looks.html`; `design/build.py` rebuilds it), each as
the desktop window and as a phone, in light and dark, for three moments:
reading an article, listening to something kept, and studying with a
stretch on repeat.

- **A. Page.** Set like a good book: serif titles, wide margins, almost no
  boxes, no covers in the list. The red margin line is the only colour.
- **B. Shelf.** Covers and colour. Each shelf has its own colour, which
  tints its screens. The player floats over the page.
- **C. Desk.** A tool for every day: cooler, tighter, more on screen.

Fixed whichever is chosen: typefaces shipped inside the app; text contrast
of at least 4.5:1 in both themes; light and dark designed as equals; plain
CSS with no framework, the same on Android's WebView and the desktop
webviews; Arabic and other right-to-left text set at a size that reads as
well as the Latin beside it; the words stay plain.

The same page has four ideas for the app's icon: the margin, the fool's
cap, play on paper, the letter. The one chosen is made into every size the
platforms want from one drawing, Android's included.

Decided (2026-12-13): **B, Shelf**. Small and crammed suits people who
like tools; this is for everyone else. As built:

- **A shelf's colour** tints the page while you are on it. News, Keep and
  Study have theirs (clay, plum, moss); a shelf you add takes the next of
  six. The colour is the device's own and is not synced. Choosing one is
  left for later.
- **Every feed has a cover.** A podcast names one in its feed. A blog
  usually does not, so the icon of its site is used: the one it offers for
  a phone's home screen, else the largest it names, else `favicon.ico`.
  The cover is fetched once, when the feed is followed or next fetched,
  shrunk to at most 256 pixels and kept beside what was fetched. It is
  never synced, and showing it asks nobody for anything, so it does not
  have the problem pictures in articles have (§9.2). If the feed later
  names a different picture, that is fetched; if none can be had, it is
  tried again after a fortnight. A feed with no cover shows its initials
  on a colour of its own.
  The page is handed each cover once and holds it as a picture of its
  own (a `blob:` address), which the page's content policy allows for
  pictures only.
- **A list reads no words.** Drawing a shelf reads each entry's title and
  dates, not its text; the text is read when the entry is opened. A shelf
  of a thousand episodes is then quick to switch to.
- **Every feed has a page.** Pressing a feed shows its cover, who makes
  it, what it says about itself, the shelf it is on, a way to its site,
  and its entries. An entry names its feed, and that leads to the page.
- **The player floats** over the bottom of the window, with the cover of
  what is playing.
- **The lesser things to do** (fetch new, new shelf, import, export) are
  under More, so the side of the window holds only shelves, feeds and
  Follow.
- On a shelf where finished things stay, a feed's history is shown the
  same as the rest; it is greyed only where finished things go.

**Round three of the mock-ups, decided 2026-12-13** (`design/screens.html`,
parts 5 to 9; none of it built yet):

- **Up next** is a line of your own across shelves. Any episode can be
  told to play next or play last; the line shows at the foot of the full
  player and opens to be put in order. With the line empty, the shelf's
  own rule applies. It is yours, so it is recorded as changes.
- **Finding things** is one screen behind Follow: one box for a name or
  an address; before anything is typed, what your feeds recommend and the
  lists you follow. A search says where it was looked up. Which
  catalogue is asked is in §6.3, and is not Podcast Index: it needs a
  key, and this app cannot keep one.
- **Devices**: the code to read, the moment of pairing, and a failure
  screen that says what to check, gives the firewall command, and offers
  a file instead.
- **The first time** there is no tour: the real first screen, each shelf
  saying in a line what it is for, and one button to follow something.
  Once finding things works well, a short opening screen that leads into
  it may be worth having; not before.
- **A shelf's settings** open on what the shelf is for (catching up,
  keeping, studying) with a sentence saying what that means; the settings
  themselves, in four groups, are behind *Change the details*.

**The phone's first screen, as built (2026-12-13).** In a narrow window
the first screen is every shelf as a wide bar in its colour, saying what
is waiting, with the covers of its feeds three across beneath it, and the
scrapbook as a last bar. A bar opens the shelf; a cover opens the feed. A
button at the top left opens the side menu, which is the same list of
shelves and feeds the desktop shows down its side, with Follow and More
at its foot. It opens from the button only, never by swiping from the
edge, which belongs to the phone's own way back.

**Changed 2026-12-14, after use on a phone:** the first screen was too
big and its bars took too much room. Now the covers stand *on* their
shelf: a row of small covers, five across on a phone, and under them the
shelf itself, a slim strip in its colour carrying its name and what is
waiting. A shelf with nothing on it is the strip alone. Covers carry no
names there (the side menu has them); a number on a cover is still what
is new. The scrapbook and Discover are not shelves, so they are plain
rows under the shelves, as they are in the side menu. This replaces
"wide bar, three across" above and in the decision below.

**On trial (2026-12-14, branch `stitch-first-screen`): Broadsheet Rack.**
A first screen drawn by the project's owner in Stitch, built to see it
in the real app. Not yet decided. Warm paper instead of the shelf's
tint; a masthead in a serif (Newsreader) saying the day and what is
waiting; a strip of the shelves with their counts; each shelf a tray of
small named covers, scrolling sideways, with a place to add one, over a
lip in the shelf's colour, and under the lip what is next on that shelf,
which opens it. The scrapbook and Discover are rows under a rule. Body
type is Plus Jakarta Sans and figures are JetBrains Mono; all three
faces are open-licensed and carried in the app. Only the first screen
and the front of Discover have this look so far: every other screen is
still Shelf, so going in changes typeface and colour. Discover's front
in this look has **one box** for a name, the address of a site or feed,
or the address of a list; its button says which it will be (Go,
Follow, Open), and an address that turns out to hold a list opens as
one. The shelf to put a thing on is chosen by pressing its name. Lists
you follow are tiles, with the open index above them and "Bring in
feeds" from a file beside them. This sets aside the three equal cards
of §6.5 for as long as the trial lasts. The design's own words for the
box ("RSS, podcast, or OPML URL") are put plainly.

The player and an entry's page are in the trial too (2026-12-14). At
rest the player is docked along the foot of the window on paper, not a
dark bar floating over it. Repeating a stretch is one control in three
states: "A–B", then "A 1:58 → B" with A marked on the line, then
"1:58–2:12" with both marked and the stretch coloured; pressing it
again stops. "Clip 30s" keeps the last half minute and says so in the
player with Undo, which takes it straight back out. An entry's page has
a serif title, its shelf and "On this device" as small labels, Pin and
the three dots at its top, and a Play button only while that entry is
not the one in the player. The feed's own words are set as they come.
The player opened full is in the trial as well: paper, not the dark
wash of the shelf's colour. Its top has the way down, "Playing from
Study" as a small label. The notes take the room there is. Under the line are the
speed (with a step either way on a shelf to work at) beside the
buttons that play, then one row under a rule, each a mark over a word:
Sleep, A–B, Clip 30s, Up next. While a stretch repeats, "Clip 30s"
becomes "Clip A–B" and keeps that stretch.

Changed 2026-12-14, from use: the player opened full has one layout on
every shelf, not a cover layout and a notes layout to swap between.
Its body is set like the entry's own page: what was kept from it,
each a row that plays, then the feed's words with no box round them.
The large cover and the button that swapped to it are gone. The
two screens are built from the same parts under the same rules: a top
row with a rule under it (the way down and "Playing from Study" where
the page has Pin and its dots), the line saying where it is from, the
title, the shelf and "On this device" as labels, the kept clips and
the words, at an entry page's width, on the same paper. Only what is
under them differs: the player's controls. The design's small label of each shelf's
manner ("Skim & Queue") is left out, as there is nothing to say it
from. A dark version was made up to match, since the design had none.

Still to do in this look: the phone's own screens (the full-screen player
in the mock-up), choosing a shelf's colour, and movement between screens.

Decided (2026-12-13): **the icon is a bookshelf**: two books standing and
two lying in a stack, in four of the shelf colours, on a shelf. It is drawn
once, in `app/src-tauri/icon-source/` (the whole icon; the foreground and
background Android layers itself; one colour for Android's themed icons),
and every size is made from that with
`npm run tauri icon src-tauri/icon-source/icons.json` in `app/`. The same
drawing is the mark inside the app. The Android sizes are made already and
wait in `app/src-tauri/icons/android`; run the command again once the
Android project exists, so they are copied into it.

**Open:** the name and the mark want checking against registered trade
marks before anything is published.

**The screens still to build** are being mocked up before they are built,
in `design/screens.html` (built from `design/screens-src.html`).

**Decided (2026-12-13): on a phone, covers first, in shelves.** The first
screen is every feed as a large cover, three across, grouped under its
shelf. Each shelf is a wide bar in its own colour, too big to miss, that
says what is waiting; tapping it opens the whole shelf, everything on it
mixed together in the shelf's order. Tapping a cover opens that feed
alone. A number on a cover is what is new there.

The same shelves and feeds can be reached by name as well: the list that
sits down the side on the computer opens on a phone from a button at the
top left of the first screen. More than one way to the same place suits
different people, and this one is the same list in both places, not a
second thing to build. It opens from its button only, never by a swipe
from the edge, which on Android means go back.

**Decided (2026-12-13), to be tried in use: the player opens full, in
one of two layouts.** Pressing the small player opens it over the whole
window (the whole screen on a phone); the arrow at its top, or Escape,
puts it back.

- *Plain*: the cover leads, then the title, the line, the controls and
  the speed. *Notes* swaps the cover for the episode's notes and back.
- *Working*, for going over the same thing: the notes are on screen all
  the time, the stretch being repeated is marked on the line, and
  *Slower* and *Faster* are one press each.

It opens working where the shelf is set to play things again or the
episode is pinned, and plain otherwise. A button at its top right swaps
between the two, and the choice holds for that shelf until the app is
closed. "Notes" are what the feed gives as the episode's description,
made safe like any other words from a feed, with pictures held back.
Many feeds give little; the working layout is only as good as they are.
Both layouts are the one player, laid out twice: the same controls, not
two sets. The skip buttons carry the number of seconds the shelf sets
for them.

*Sleep*, in both layouts, stops the playing by itself: after 5, 15, 30, 45
or 60 minutes, or after this episode, the next episode, or two more
episodes. While it is set it says how
long is left; choosing "do not stop" clears it. The sound falls away over
the last few seconds, so it does not stop with a jolt, and where it
stopped is recorded like any other pause. At the end of an episode it
stops there even where the shelf would play it again or play the next.
It is set for the one time and forgotten once it has stopped: it is not a
setting, and is not synced.

**Sleep by episodes (2026-12-29, asked for in use).** The choices are
headed "Stop playing after" and so say only "This episode", "The next
episode" and "2 more episodes": the first was "At the end of this
episode", which was long. Each episode that plays to its end is one
counted, the same one played again included. What plays in between is
what would have played anyway: the line, then the shelf's rule. Where
nothing would have played next, playing stops there and the sleep is
forgotten. While it is set the choice says "Stops at the end", "Stops
after the next" or "Stops after 2 more", and under the button "At end",
"Next" or "2 more". A phone's player is given only as many to go on to
as are left, so it stops in the right place with the app closed. One
case leans on the page: a shelf that plays the same one again, with
more than this episode left to count, is stopped by the page and not by
the phone's player, so with the app gone it plays on.

Clips, drawn in the mock-ups, are not built: a clip keeps its own audio
(§5), and how that audio is cut is still open (§11).

**Decided (2026-12-13): the entry page says what is so, and asks for
little.** Under the title is one quiet line of what is true of the entry:
on this device (or downloading, or waiting), the whole article from its
site, how often it has been read or heard and when. Buttons are kept for
what the person decides often: play, and pin. Everything else is under
the three dots, and pressing the quiet line opens the same menu: download
or remove it, the whole article or what the feed gave, mark as finished
or new, keep on a shelf, open in the browser. New things the app does by
itself add words to the line, not buttons. The same on a phone and a
computer.
Then clips and the scrapbook, lists and search, devices, first run, and
grouping the shelf settings.

**No dialogs (decided 2026-12-14, from use on a phone).** Nothing in
the app opens as a box floating over the screen. What used to (a
shelf's settings, fetching and downloads, a new shelf, sharing a
shelf, keeping a clip, up next, and the questions asked before
something is removed) is a page: the whole screen on a phone, with a
way back at its top and the phone's own way back working; the
right-hand pane on the desktop, where an entry's page goes. Settings
are set out as a phone sets them out: rows in groups under small
headings, the name of the thing on the left and its choice on the
right, taking effect as they are changed.

### 9.4 Working with no connection

**Decided (2026-12-13): the app is for use with no connection.** Looking
for new things and downloading go on by themselves, by rules, so that
what you want is already on the device when you sit down with it.

What is on the device:

- **Articles**: what the feed gave of their words, always, from the
  moment they are fetched. A *downloaded* article is all there: its
  pictures, and the whole of its words where the feed gave only an
  opening (§9.5).
- **Covers**: always (§9.3).
- **Episodes and whole articles**: by each shelf's two settings.

**Download** says what a shelf brings onto the device by itself:

- *The next few of each feed*: the first *n* not yet finished, in the
  shelf's own order. On a shelf that is newest first these are the newest;
  on one that is oldest first they are the next lessons, moving on as each
  is heard. A feed's history (§7) does not count where finished things go.
- *Everything.*
- *Only when asked.*

**One rule for everything on the shelf** (decided 2026-12-13). The
download rule covers articles as it covers episodes: nobody should have to
press Download on each article of a shelf that is set to bring things by
itself. Downloading an article means:

- its pictures are fetched once, each from its own site, kept beside the
  episodes and shown from the device from then on with no asking. Only
  true pictures are kept, told by what the file holds and not by its
  name; drawings in SVG are not. A shelf set to leave pictures out (§9.2)
  brings none;
- where the feed gave fewer than 250 words, the article's own page is
  fetched and the article picked out of it (§9.5). It is kept only if it
  is at least twice as long as what the feed gave, so a short piece that
  really is short stays as it was.

This is in keeping with asking before showing pictures. That asking is
there because a picture loaded as you read tells its site that you read
it, and when. Pictures brought ahead of time by rule, for everything
alike, tell the site only that the feed is followed, which fetching the
feed already told it. On a shelf that downloads only when asked, nothing
is fetched unasked and articles ask about their pictures as before.

If the connection is down when an article's turn comes, it is tried again
later, like an episode.

**Removing downloads** says when a shelf lets go: as soon as an episode is
finished, a number of days after it is finished, or never. Nothing that
has not been finished is removed by this rule. An article is finished
by being opened, so "as soon as it is finished" would take its pictures
away while it was being read: an article's download is kept for a day
after it is finished instead.

What is pinned (§4) is downloaded whatever its shelf says, and kept while
it is pinned.

By hand, on any entry: *Download* brings it whatever the shelf says, and
*Remove download* takes it off and stops the shelf bringing it back.
Something asked for by hand after it was finished is not removed until it
is finished again.

Each device has two settings of its own, never synced:

- **Look for new things**: every 15 minutes to twice a day, or only when
  asked. An hour unless changed.
- **Room for downloads**: 5 GB unless changed. When it is full, downloads
  that their shelf no longer asks for go first, oldest first (an episode
  that was one of "the next three" and no longer is). What was asked for
  by hand, and what a shelf still asks for, is never removed for room; if
  that is not enough, downloading stops and the entry says there is no
  room.

As built:

- The shell does this work itself, apart from the interface: a loop that
  looks at feeds that are due, removes what should go, and downloads what
  is wanted one at a time, most wanted first (asked by hand, then shelf by
  shelf in order). Anything the person does wakes it at once. The
  interface asks every second or two whether anything has changed and
  draws again if so, keeping the reader's place.
- A download that fails is left for an hour. A download is not removed
  while it is being played.
- Downloads are files in `downloads` beside the store, named by entry.
  They belong to the device: which are held is not synced, so a phone and
  a computer each follow the shelf's rule for themselves.
- **Playing a download on a computer.** The page's player takes an
  address, and the webviews do not reliably play audio from an app's own
  scheme. So the shell serves downloads over HTTP on the loopback address
  only, on a port chosen afresh at each start, under a long random word
  made at start; a request without the word gets nothing, and only
  downloads are served, looked up by entry and never by a path from the
  request. On Android the player reads the file directly and none of this
  is used.

Not built yet:

- **Looking and downloading while a computer's app is closed.** This is
  the app staying in the tray, which syncing also needs (§8).
- Only while charging: a rule for the phone, not asked for yet.
- Downloads from the command line.

**On the phone, with the app closed (built 2026-12-14).** The phone is
asked to wake the app now and then when there is a connection, as
often as this device is set to look for new things (the phone allows
no oftener than every quarter of an hour, and stretches the wait
while it lies idle). Each time, the app does one round of what it does
when open: looks for new things, downloads what the shelves ask for,
removes what they say should go. No window is opened and nothing is
shown. A device looks once a day unless set otherwise (decided
2026-12-14; it was every hour), and "Fetch new" looks now. Set to never look, the phone is not asked at all. The phone
gives such work about ten minutes; a round stops short of that, and a
download it had to leave is begun again the next time. (A download
too large to arrive in that time comes when the app is open. Carrying
on from where it stopped is not built.)

**Downloads wait for wi-fi (built 2026-12-14).** Where the phone says
the connection is one that is paid for by the amount used (mobile
data, or wi-fi marked so), what the shelves download by themselves
waits. Looking for new things goes on, being small, and so does a
download asked for by hand: the person chose it. "Downloads on mobile
data" in this device's settings lets them all through. The setting is
shown only where the device says what its connection is; a computer
does not, and downloads there are never held back.

**No connection is not a feed's fault (decided 2026-12-14, from use
on a phone).** A phone asleep often has no network for the app, and
the look for new things that fell then marked every feed as failing
for an hour. Now, when a round of looking reaches nothing at all, it
is taken as no connection: nothing is noted against any feed, and the
round is tried again in five minutes. Only when some feeds answer and
others cannot be reached, or nothing has been reached for a quarter
of an hour, is the failure noted against the feed. A feed marked as
failing is tried again every quarter of an hour, and when the app is
next opened, however long the device waits between looks: found in
use, where looking once a day left the mark standing for a day. A download that
could not reach its site is tried again after ten minutes, not an
hour.

**Links, and what was embedded (2026-12-15, from use).** A link in
an article opens in the person's browser, or in the app that takes
such a link (a video's own app, say). It is not asked about each
time: a small arrow after the link says before it is pressed that it
leaves the app. A frame in an article (a video, most often) is never
shown, being someone else's page run inside this one. In its place
is a line to press, "Watch the video on YouTube" or "Open what was
embedded here, from" its site, which leaves the app the same way.

**About (2026-12-15).** Under More, a page that says what Foolscap
is, its version and licence, and two ways out: to its code on GitHub,
and to buy its maker a coffee. Nothing is asked for and nothing is
sent; each is a link, opened in the browser.

### 9.5 Whole articles

Many news sites put only a sentence or two of each article in their feed.
The whole of it is on the site.

- **By hand.** An article has *Get the whole article*. The app fetches the
  article's own page, picks the article out of it (leaving the site's
  menus, adverts and footers), and keeps that beside what the feed gave.
  A line above the words says it is the whole article, fetched from its
  site, with a way back to what the feed gave.
- **For a feed.** A feed's page has a setting: *articles as the feed gives
  them* (how every feed starts) or *articles whole, from the site*. Set to
  whole, the work behind the scenes (§9.4) fetches each new article as it
  arrives, a few at a time, so they are there with no connection. What is
  new means not finished and not part of the feed's history; what is
  pinned counts too. One that was missed is fetched on being opened. The
  setting is yours, like the shelf a feed is on: it is a change and
  reaches your other devices, each of which then fetches for itself.
- **By the shelf.** A shelf's download rule brings the whole of a short
  article along with its pictures (§9.4), with nothing set on the feed.
  The feed's setting is for feeds whose openings are long enough to pass
  for articles, and for shelves that download only when asked.
- Fetching a page tells its site, as visiting it would. So nothing is
  fetched whole unless asked for: by the button, by the feed's setting, or
  by the shelf's download rule.
- What is picked out is treated as untrusted, like anything from a feed:
  it is made safe where it is shown, and its pictures are held back by
  the shelf's rule (§9.2). Downloading the article (§9.4) keeps the
  pictures of the whole article.
- A page with no article to pick out (one that wants signing in to, or is
  drawn by scripts) is said so, and the feed's own words stay. For a feed
  set to whole, such an article is left for a day before being tried
  again.
- The whole text is kept with what was fetched, and goes if the feed is
  unfollowed. It is not synced.

The picking out is done by `dom_smoothie`, a port of the reader mode in
Firefox. Tried on The Guardian, BBC News and NPR, whose feeds carry 20 to
100 words an article: each came back whole, 300 to 1,100 words.

**Open:** paid articles. Nothing here signs in, so a paid article gives
only what the site shows a stranger.

## 10. Build plan

1. **Spike**: Android background playback in Tauri (§9.1). Done on the
   emulator and on a real phone.
2. **Core and CLI**: fetch and parse feeds of both kinds, shelves and
   their rules, state as ops. Subscribe, list, mark heard, from the
   command line. Done: `core/`, `cli/`, and their tests. Not in it yet:
   arranging a shelf by hand, and fetching an article's full text.
   Downloading is built (§9.4), in the app and not yet on the command
   line.
3. **Desktop app**: subscribe by address, OPML in and out, read, play,
   shelves. Usable daily for reading. First version built (§9.2).
4. **Android app**: the same, with downloads and the player from the
   spike. Usable daily in place of Pocket Casts. Import from Pocket
   Casts by OPML.
5. **Pairing and meeting** over the home network (§8).
6. **Clips and the scrapbook** (§5), then clip bytes over sync.
7. **Lists and recommendations** (§6.1, §6.2), then search (§6.3).

Steps 6 and 7 are what make it different, and come after 3 to 5 because
they are worth nothing until the app is used every day.

## 11. Open questions

0. **To do, noted 2026-12-13: playing things in an order of your own
   choosing.** Pocket Casts has "Up Next", a line of episodes to play one
   after another, added to from anywhere and put in order by hand. Worth
   having, and to be drawn with lists and search. It needs a word: "list"
   is already taken here for a followed set of feeds (§6.1), so this is
   "up next" or "the line", not a list.

1. Shelf settings for articles (§4).
2. (Settled: §5, a marker at once, then cut behind the scenes.)
3. Which search index, and where its key lives (§6.3).
4. Which lists are offered at first run (§6.1).
5. Feeds that move or have unreliable entry ids (§7.2).
6. Article text: show what the feed carries, or fetch the full page and
   tidy it. Many feeds carry only a summary.
7. When old ops are thrown away. Positions and heard marks accumulate.
8. Right-to-left text throughout, since Arabic is a first use.
9. (Settled: §9.2, a feed's history is not new.)
10. Sleep earbuds pause the player when they decide the listener is
    asleep (seen in the spike with Ozlo Sleepbuds). Worth a sleep timer,
    and an easy way back to where one actually stopped listening.
11. How the player's process tells the core what happened while the app
   was closed, and how it learns what to play next (§9.1).
