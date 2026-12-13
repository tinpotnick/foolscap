# Working on Foolscap

- `SPEC.md` is the design and the record of decisions. Change it first when
  behaviour changes, and bump its draft number.
- Plain words throughout the app, the command line and the documents:
  shelf, feed, entry, clip, list, device. No jargon, no exclamation marks.
  Messages a person will read say what happened and what to do.
- Layout: `core/` (feeds, shelves, state as numbered changes; no interface),
  `cli/` (the core on the command line), `shell/` (what the app does short
  of drawing it, and the development bridge), `app/ui` (the interface, plain
  HTML, CSS and JavaScript with no build step), `app/src-tauri` (the
  window), `spike/` (the throwaway Android playback test, kept for its
  findings).
- Two test suites, both to pass before a commit: `cargo test`, and
  `npm run test:screens` in `app/` for the screens. A change to a screen
  gets a screen test; a fault found in use gets the test that would have
  caught it. Tests never touch the network: sample feeds are in
  `core/tests/feeds`, and the screen tests serve their own.
- Anything from a feed, or picked out of a site's page for a whole
  article, is untrusted. HTML reaches the interface only
  through `safe_html` in the shell; never widen the page's content policy
  to let scripts or styles in from elsewhere.
- What is yours (subscriptions, shelves, what was heard) goes through
  `Store` as changes. What is fetched is kept beside it and never synced.
- Sibling project `../topdrawer` is the model for the sync design, the
  Tauri layout and the tone of the documents.
