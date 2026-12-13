# Foolscap

**A podcast player and feed reader that is yours.** No account, no
server, and nobody in the middle deciding what you see.

> **Early days.** There is a first desktop app for trying things out, a
> command line, and a test that a player can run properly in the
> background on Android. No phone app yet, and nothing to install.

## What it is for

- **It does not assume everything is news.** Each shelf says how its
  contents are treated: news to get through and clear, a music show to
  come back to, a language lesson to hear ten times, slowly, with a count
  of how often you have.
- **Podcasts and blogs together.** Both are feeds; one app follows both.
- **Finding things without a ranking.** Lists that people publish, and
  what the feeds you already follow recommend. No chart, no "for you".
- **Keeping the part that mattered.** A passage or a stretch of audio,
  cut out and kept in one scrapbook.
- **Your phone and computer in step** over your home network, with
  nothing stored anywhere else.

Only the first two are built. The design, and what is and is not done,
is in [SPEC.md](SPEC.md).

## Trying the desktop app

    cd app
    npm install
    npm run tauri dev

Or, to work on the interface in a browser with nothing to rebuild:

    cargo run -p foolscap-shell --example bridge -- /tmp/foolscap-dev app/ui
    # then open http://127.0.0.1:7879/

Tests: `cargo test`, and `npm run test:screens` in `app/`.

## Trying the core from the command line

    cargo build
    alias foolscap=$PWD/target/debug/foolscap

    foolscap add https://podcasts.files.bbci.co.uk/b006qykl.rss --shelf Keep
    foolscap add simonwillison.net          # a site's address will do
    foolscap list                           # every shelf
    foolscap list Keep -n 5
    foolscap show <entry>                   # the eight characters at the start of a line
    foolscap done <entry>
    foolscap keep <entry> Study             # one episode, apart from its feed
    foolscap shelves                        # how each shelf treats things
    foolscap shelf set Study speed 0.7
    foolscap import pocketcasts.opml --shelf News
    foolscap export -o mine.opml

It keeps its store in `~/.local/share/foolscap`, or the folder given with
`-C`. The command line plays nothing; it is the part underneath.

## Licence

MIT.
