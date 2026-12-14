# The open index

A catalogue of lists, for Foolscap and for anything else that reads OPML.
It is a catalogue of *lists that people keep*, not of every podcast and
blog there is. It is small on purpose: a handful of plain files.

This is a first copy, made to see whether the idea is usable. It is not
published anywhere yet.

## What is here

- `index.opml` is the top. It names lists, under headings.
- `podcasts/` holds one list for each subject. These are a starting set
  chosen by the project so that the index is not empty. None has a
  keeper yet.
- `reading/` holds lists of sites to read, one for each subject: the
  large newsrooms, smaller independent ones beside them, magazines, and
  single writers. Also a starting set with no keeper yet. Each feed is
  one the site publishes itself.
- The blog lists are not here at all. `index.opml` points to the lists
  that [ooh.directory](https://ooh.directory/) publishes itself, one for
  each of its subjects. Its keeper chooses what is on them.

So there are two kinds of line in `index.opml`:

```xml
<!-- a list kept in this index, named by its path -->
<outline type="include" text="History" url="podcasts/history.opml"/>

<!-- a list its keeper publishes at their own address -->
<outline type="include" text="Blogs: Science" url="https://example.org/science.opml"/>
```

The second kind is the better one. If you keep a list of your own
anywhere on the web, one line here points to it and the list stays yours.

## Proposing a change

Everything is a plain file, and every change is public.

- **To add a podcast or a site to a list here**, add one line to that
  list's file: its name, the address of its feed, the address of its
  site, and a sentence saying what it is in its own words.
- **To add a list you keep elsewhere**, add one line to `index.opml`
  pointing to it.
- **To keep one of the lists here**, say so. A keeper is the person who
  agrees changes to that file, and their name goes in the file's head as
  `ownerName`.

Run `python3 check.py` before proposing. It reads every file and says
what is wrong with any of them. Add `--fetch` to ask each feed whether it
still answers.

## A list from a network's page

Many who make a lot of shows name them all on one page of their site,
and publish no list. `tools/from-page.py` turns such a page into a draft
list for a person to check:

    python3 tools/from-page.py https://www.prx.org/shows --title "PRX" -o drafts/prx.opml

It follows each link that might be a show, finds the podcast feed there,
and writes the draft with a report beside it of what it left out and
why. It asks each site only a few things, slowly, and keeps to what the
site's robots file allows.

A draft is not a list. Nothing in `drafts/` is named by `index.opml`, and
the app does not carry it. Read the draft, take out what does not
belong, and then do one of two things, the first for preference:

1. Send it to whoever keeps the page and ask them to publish it at an
   address of their own. Then one line in `index.opml` points to theirs,
   and it stays right without anyone here doing anything.
2. Move it to `networks/`, name a keeper in it, and add a line to
   `index.opml`. Someone here then has to run the tool again now and
   then to keep it right.

## What belongs

- Feeds that anyone can fetch with no account and no key.
- Things a person chose. A list of thousands is a catalogue, and Foolscap
  keeps only the first 2,000 names of any one list.
- A description is what the thing says about itself, in a sentence. No
  rankings and no praise.
- A picture, if you have its address: `imageUrl` on the outline, pointing
  at the podcast's own cover where its feed keeps it. Foolscap shows it
  beside the name, and falls back to the site's icon without one.

## How the first set was made

The names in `podcasts/` were chosen by hand in December 2026: about six
long-running shows for each of twenty subjects. Each feed address was
looked up by name in Apple's public search, then fetched to make sure it
answers as a feed. The descriptions are the first sentence of what each
feed says about itself. A few names were left out because the lookup
found the wrong show or the feed did not answer.

It leans towards shows in English from Britain and the United States,
and towards the well known. That is a fault of a first set made by one
hand, and the reason each list wants a keeper who knows its subject.
