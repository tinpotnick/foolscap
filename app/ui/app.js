// The Foolscap interface. It draws what the shell tells it and asks the
// shell to make every change; it keeps nothing of its own but what is on
// the screen and where the player has got to.

const tauri = window.__TAURI__;

async function call(command, args = {}) {
  if (tauri) return tauri.core.invoke('call', { command, args });
  // Development bridge (shell/examples/bridge.rs).
  const reply = await (await fetch('/call', { method: 'POST', body: JSON.stringify({ command, args }) })).json();
  if ('error' in reply) throw reply.error;
  return reply.ok;
}

const $ = (id) => document.getElementById(id);

/// Development: say something on the terminal the app was started from.
const note = (words) => { if (tauri) tauri.core.invoke('note', { words }).catch(() => {}); };

/// Make an element: h('button', { class: 'x', onclick: f }, 'words', child).
function h(tag, props = {}, ...children) {
  const el = document.createElement(tag);
  for (const [name, value] of Object.entries(props)) {
    if (value === false || value == null) continue;
    if (name.startsWith('on')) el.addEventListener(name.slice(2), value);
    else if (name === 'class') el.className = value;
    else if (name in el && name !== 'list') el[name] = value;
    // A state said to assistive tools is the word true, not an empty mark.
    else el.setAttribute(name, value === true ? (name.startsWith('aria-') ? 'true' : '') : value);
  }
  el.append(...children.filter((c) => c != null && c !== false));
  return el;
}

// Icons are drawn as lines, except the few that read better filled.
const ICONS = {
  play: ['<path d="M8 5.2v13.6a.7.7 0 0 0 1.06.6l11.1-6.8a.7.7 0 0 0 0-1.2L9.06 4.6A.7.7 0 0 0 8 5.2Z"/>', true],
  pause: ['<rect x="6" y="4.5" width="4.2" height="15" rx="1.2"/><rect x="13.8" y="4.5" width="4.2" height="15" rx="1.2"/>', true],
  // A wide ring with room in it for the number of seconds, and the
  // arrowhead on the ring, clear of the number.
  back: ['<path d="M12.4 1.9v5.2L8.6 4.5Z" fill="currentColor" stroke-width="1.2"/><path d="M12 4.5A8.5 8.5 0 1 1 4.64 8.75"/>'],
  forward: ['<path d="M11.6 1.9v5.2l3.8-2.6Z" fill="currentColor" stroke-width="1.2"/><path d="M12 4.5A8.5 8.5 0 1 0 19.36 8.75"/>'],
  plus: ['<path d="M12 5v14M5 12h14"/>'],
  lock: ['<rect x="5.5" y="10.5" width="13" height="9" rx="2"/><path d="M8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5"/>'],
  paste: ['<rect x="6" y="5" width="12" height="15" rx="2"/><path d="M9.5 5V4a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v1M9 11h6M9 15h4"/>'],
  search: ['<circle cx="10.8" cy="10.8" r="6.3"/><path d="M15.6 15.6 20 20"/>'],
  list: ['<path d="M9 7h11M9 12h11M9 17h11"/><circle cx="4.6" cy="7" r="1.1" fill="currentColor"/><circle cx="4.6" cy="12" r="1.1" fill="currentColor"/><circle cx="4.6" cy="17" r="1.1" fill="currentColor"/>'],
  menu: ['<path d="M4 7h16M4 12h16M4 17h16"/>'],
  more: ['<circle cx="5" cy="12" r="1.6"/><circle cx="12" cy="12" r="1.6"/><circle cx="19" cy="12" r="1.6"/>', true],
  sliders: ['<path d="M4 7h9m4 0h3M4 17h3m4 0h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>'],
  check: ['<path d="M5 12.5l4.5 4.5L19 7.5"/>'],
  out: ['<path d="M14 5h5v5M19 5l-8 8M10 6H6a1 1 0 0 0-1 1v11a1 1 0 0 0 1 1h11a1 1 0 0 0 1-1v-4"/>'],
  loop: ['<path d="M17 3.5 20 6.5l-3 3M20 6.5H8a4 4 0 0 0-4 4v1M7 20.5l-3-3 3-3M4 17.5h12a4 4 0 0 0 4-4v-1"/>'],
  down1: ['<path d="M5 9l7 7 7-7"/>'],
  swap: ['<rect x="4" y="4" width="16" height="7" rx="2"/><path d="M5 15h14M5 19h9"/>'],
  chevron: ['<path d="M15 5l-7 7 7 7"/>'],
  into: ['<path d="M9 5l7 7-7 7"/>'],
  save: ['<path d="M12 4v10m0 0l-4-4m4 4l4-4M5 18.5h14"/>'],
  open: ['<path d="M12 14.5v-10m0 0l-4 4m4-4l4 4M5 18.5h14"/>'],
  heart: ['<path d="M12 20s-7-4.4-7-10a4 4 0 0 1 7-2.6A4 4 0 0 1 19 10c0 5.6-7 10-7 10Z"/>'],
  pin: ['<path d="M9 4h6l-.8 5.2 3 3.3V14H6.8v-1.5l3-3.3Z"/><path d="M12 14v6"/>'],
  moon: ['<path d="M19.5 14.2A7.8 7.8 0 0 1 9.8 4.5a7.8 7.8 0 1 0 9.7 9.7Z"/>'],
  page: ['<path d="M7 3.5h7L18.5 8v11a1.5 1.5 0 0 1-1.5 1.5H7A1.5 1.5 0 0 1 5.5 19V5A1.5 1.5 0 0 1 7 3.5Z"/><path d="M8.5 12h7M8.5 15.5h7M8.5 8.5h3"/>'],
  clip: ['<circle cx="6.5" cy="7" r="2.5"/><circle cx="6.5" cy="17" r="2.5"/><path d="M8.6 8.4 20 17M8.6 15.6 20 7"/>'],
  line: ['<path d="M4 6h11M4 12h11M4 18h7"/><path d="M17 14l4 3-4 3z" fill="currentColor"/>'],
  up: ['<path d="M6 14l6-6 6 6"/>'],
  downward: ['<path d="M6 10l6 6 6-6"/>'],
  cross: ['<path d="M6 6l12 12M18 6L6 18"/>'],
  down: ['<path d="M12 4v11m0 0 4.5-4.5M12 15l-4.5-4.5M5 19.5h14"/>'],
  held: ['<circle cx="12" cy="12" r="9" fill="currentColor" stroke="none"/><path d="M12 7.5v8m0 0 3.2-3.2M12 15.5l-3.2-3.2" stroke="var(--card)"/>'],
};
function icon(name) {
  const [shape, filled] = ICONS[name];
  const holder = document.createElement('template');
  holder.innerHTML = `<svg viewBox="0 0 24 24" aria-hidden="true" fill="${filled ? 'currentColor' : 'none'}" stroke="${filled ? 'none' : 'currentColor'}" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round">${shape}</svg>`;
  return holder.content.firstChild;
}

// ---- Colours and covers -------------------------------------------------

// A shelf's colour tints the page while you are on it. The three shelves
// every device starts with have theirs; others take the next in turn.
const HUES = { news: 'clay', keep: 'plum', study: 'moss' };
const SPARE_HUES = ['sea', 'gold', 'rose', 'clay', 'plum', 'moss'];
const SCRAP_HUE = 'gold';
const DISCOVER_HUE = 'clay';
function hueOf(shelfId) {
  if (HUES[shelfId]) return HUES[shelfId];
  const others = state.overview.shelves.filter((s) => !HUES[s.id]).map((s) => s.id);
  return SPARE_HUES[Math.max(0, others.indexOf(shelfId)) % SPARE_HUES.length];
}

// Covers are kept by the shell and handed over once as pictures, so
// showing one asks nobody for anything.
const covers = new Map(); // feed id -> { tag, picture }
async function loadCovers() {
  const wanted = allFeeds().filter((f) => f.cover && covers.get(f.id)?.tag !== f.cover);
  if (!wanted.length) return false;
  const found = await call('covers', { feeds: wanted.map((f) => f.id) });
  for (const f of wanted) {
    if (!found[f.id]) continue;
    // One picture held once and pointed at by every row that shows it,
    // rather than a copy of its bytes in each.
    const bytes = Uint8Array.from(atob(found[f.id].split(',')[1]), (c) => c.charCodeAt(0));
    const old = covers.get(f.id);
    if (old) URL.revokeObjectURL(old.picture);
    covers.set(f.id, { tag: f.cover, picture: URL.createObjectURL(new Blob([bytes], { type: 'image/png' })) });
  }
  return true;
}

/// A feed's cover, or its initials on a colour of its own.
function art(feedId, title, size = '') {
  const have = covers.get(feedId);
  if (have) return h('span', { class: `art has ${size}`, 'aria-hidden': 'true' }, h('img', { src: have.picture, alt: '' }));
  const name = String(title ?? '').trim();
  const words = name.split(/\s+/).filter((w) => /\p{L}|\p{N}/u.test(w));
  const first = (w) => [...w].find((c) => /\p{L}|\p{N}/u.test(c)) ?? '';
  const letters = (words.length > 1 ? first(words[0]) + first(words[1]) : [...(words[0] ?? '')].slice(0, 1).join('')).toUpperCase();
  let sum = 0;
  for (const c of name) sum = (sum * 31 + c.codePointAt(0)) % 360;
  const el = h('span', { class: `art ${size}`, 'aria-hidden': 'true' }, letters);
  el.style.setProperty('--tint', String(sum));
  return el;
}

// ---- Words -------------------------------------------------------------

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
function day(seconds) {
  if (seconds == null) return '';
  const d = new Date(seconds * 1000);
  const now = new Date();
  if (d.toDateString() === now.toDateString()) return 'Today';
  if (now - d < 300 * 86400000) return `${d.getDate()} ${MONTHS[d.getMonth()]}`;
  return `${MONTHS[d.getMonth()]} ${d.getFullYear()}`;
}
function clock(seconds) {
  if (!isFinite(seconds) || seconds < 0) seconds = 0;
  const s = Math.floor(seconds);
  const hours = Math.floor(s / 3600);
  const minutes = Math.floor((s % 3600) / 60);
  const two = (n) => String(n).padStart(2, '0');
  return hours ? `${hours}:${two(minutes)}:${two(s % 60)}` : `${minutes}:${two(s % 60)}`;
}
function length(seconds) {
  if (seconds == null) return '';
  if (seconds >= 3600) return `${Math.floor(seconds / 3600)}h ${Math.floor((seconds % 3600) / 60)}m`;
  return seconds >= 60 ? `${Math.round(seconds / 60)} min` : `${seconds}s`;
}
const times = (n) => (n === 1 ? 'once' : n === 2 ? 'twice' : `${n} times`);

let noticeTimer;
function notice(words, stay = false) {
  $('notice').textContent = words;
  $('notice').hidden = false;
  clearTimeout(noticeTimer);
  if (!stay) noticeTimer = setTimeout(() => ($('notice').hidden = true), 5000);
}
// A message that stays can be sent away by pressing it.
$('notice').onclick = () => { $('notice').hidden = true; };
const trouble = (e) => notice(String(e?.message ?? e));

// ---- What is on the screen ---------------------------------------------

const state = {
  overview: { shelves: [] },
  view: { shelf: 'news' }, // or { feed: id }, { scrapbook: true }, { discover: true }
  was: null, // the shelf or feed last shown, for where a new thing goes
  everything: false, // show finished things where they go away
  limit: 200,
  list: null,
  open: null, // the entry in the reading pane
  clip: null, // or the clip in it
  scrap: { clips: [], headings: [] }, // the scrapbook
  line: { entries: [], seconds: 0 }, // up next
};

// On a phone the app is drawn under the phone's own bars. The Android
// app says how deep they are; elsewhere the page is told by itself.
window.foolscapSafe = (top, bottom) => {
  document.documentElement.style.setProperty('--safe-top', `${top}px`);
  document.documentElement.style.setProperty('--safe-bottom', `${bottom}px`);
};
if (window.FoolscapDevice) window.foolscapSafe(window.FoolscapDevice.top(), window.FoolscapDevice.bottom());

// The phone's own way back, asked by the Android app. Says whether
// there was anything to step out of.
window.foolscapBack = () => {
  const open = document.querySelector('dialog[open]');
  if (open) {
    closeDialog();
    return true;
  }
  if (deep === 0 && !over) return false;
  history.back();
  return true;
};

// Which pane a narrow window shows. Each step in (shelves, a list, an
// entry) is also a step in the window's history, so that a phone's own
// way back goes one step out and leaves the app only from the first
// screen. The full player and the side menu are a step each while open.
const DEPTH = { shelves: 0, list: 1, entry: 2 };
let deep = 0; // how many steps in the history holds
let over = false; // whether its last step is the player or the menu, open
history.replaceState({ deep: 0, pane: 'shelves' }, '');
function pane(name) {
  document.body.dataset.pane = name;
  const to = DEPTH[name];
  if (over) {
    over = false;
    if (to <= deep) {
      history.go(to - deep - 1);
      deep = to;
      return;
    }
    deep += 1;
    history.replaceState({ deep, pane: deep === to ? name : 'list' }, '');
  }
  while (deep < to) {
    deep += 1;
    history.pushState({ deep, pane: deep === to ? name : 'list' }, '');
  }
  if (deep > to) {
    history.go(to - deep);
    deep = to;
  }
}
function overOpened() {
  if (over) return;
  over = true;
  history.pushState({ deep, pane: document.body.dataset.pane, over: true }, '');
}
function overClosed() {
  if (!over) return;
  over = false;
  history.back();
}
window.addEventListener('popstate', (ev) => {
  deep = ev.state?.deep ?? 0;
  over = Boolean(ev.state?.over);
  // Stepped back out of a page laid over the rest: it goes, and that is all.
  if ($('dialog').open && !ev.state?.sheet) {
    $('dialog').close();
    return;
  }
  if (!over) {
    drawSideMenu(false);
    if (document.body.dataset.full) shutFull();
  }
  document.body.dataset.pane = ev.state?.pane ?? 'shelves';
  // In Discover each list opened was a step, so a step back draws the
  // one before.
  if (state.view.discover && !over) {
    if (ev.state?.found) drawFound(ev.state.found);
    else if (ways?.address && matchMedia('(min-width: 861px)').matches) drawFound({ list: ways.address, trail: [] });
    else drawFound(null);
  }
});
for (const b of document.querySelectorAll('.back')) {
  b.prepend(icon('chevron'));
  b.onclick = () => pane(b.dataset.to);
}

async function loadOverview() {
  [state.overview, state.scrap, state.line] = await Promise.all([call('overview'), call('clips'), call('line')]);
  if (player.entry) drawPlayer();
  drawShelves();
  if (state.list) drawList();
  if (await loadCovers()) {
    drawShelves();
    if (state.list) drawList();
    if (state.open) drawEntry();
    drawPlayer();
  }
}

function drawShelves() {
  const nav = $('shelf-list');
  nav.replaceChildren();
  for (const shelf of state.overview.shelves) {
    const counted = shelf.settings['count-new'];
    nav.append(
      h('button', { class: 'shelf', 'data-hue': hueOf(shelf.id), 'aria-current': state.view.shelf === shelf.id, onclick: () => show({ shelf: shelf.id }) },
        h('span', { class: 'dot' }),
        h('span', { dir: 'auto' }, shelf.name),
        counted && shelf.waiting ? h('span', { class: 'count' }, String(shelf.waiting)) : null),
    );
    for (const feed of shelf.feeds) {
      nav.append(
        h('button', {
          class: `feed${feed.problem ? ' trouble' : ''}`,
          title: feed.problem ? `Last fetch failed: ${feed.problem}` : feed.title,
          'aria-current': state.view.feed === feed.id,
          onclick: () => show({ feed: feed.id }),
        },
          art(feed.id, feed.title, 'tiny'),
          h('span', { dir: 'auto' }, feed.title),
          counted && feed.waiting ? h('span', { class: 'count' }, String(feed.waiting)) : null),
      );
    }
  }
  drawHome();
  // What has been cut out and kept, from every shelf.
  nav.append(h('button', { class: 'scrap', 'data-hue': SCRAP_HUE, 'aria-current': Boolean(state.view.scrapbook), onclick: () => show({ scrapbook: true, heading: null }) },
    icon('clip'), h('span', {}, 'Scrapbook'),
    state.scrap.clips.length ? h('span', { class: 'count' }, String(state.scrap.clips.length)) : null));
  // Where things to follow are found.
  nav.append(h('button', { class: 'discover', 'data-hue': DISCOVER_HUE, 'aria-current': Boolean(state.view.discover), onclick: () => show({ discover: true }) },
    icon('search'), h('span', {}, 'Discover')));
  const feed = state.view.feed && allFeeds().find((f) => f.id === state.view.feed);
  document.body.dataset.hue = state.view.discover ? DISCOVER_HUE : state.view.scrapbook ? SCRAP_HUE : hueOf(feed ? feed.shelf : state.view.shelf ?? 'news');
  document.body.dataset.view = state.view.discover ? 'discover' : state.view.scrapbook ? 'scrapbook' : state.view.feed ? 'feed' : 'shelf';
}

// The first screen in a narrow window: each shelf a wide bar saying what
// is waiting, the covers of its feeds beneath it. The side menu holds
// the same things as a list, for those who would sooner have that.
const DAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];
// Only a narrow window has the first screen; a wide one has the side
// menu instead, and is not given a second copy of everything to carry.
const narrow = matchMedia('(max-width: 860px)');
narrow.addEventListener('change', () => drawHome());
function drawHome() {
  const home = $('home-shelves');
  if (!narrow.matches) return home.replaceChildren();
  const shelves = state.overview.shelves;
  const waiting = shelves.reduce((sum, s) => sum + (s.settings['count-new'] ? s.waiting : 0), 0);
  $('home-edition').textContent = `${DAYS[new Date().getDay()]} edition · ${waiting ? `${waiting} waiting` : 'nothing new'}`;
  // At a glance: each shelf and what is waiting on it. Pressing one
  // brings its rack into view.
  const glance = h('div', { class: 'glance' }, ...shelves.map((shelf) => h('button', {
    'data-hue': hueOf(shelf.id),
    'aria-label': `Go to ${shelf.name}`,
    onclick: () => document.getElementById(`rack-${shelf.id}`)?.scrollIntoView({ behavior: 'smooth', block: 'start' }),
  }, h('span', { dir: 'auto' }, shelf.name), shelf.settings['count-new'] ? h('i', {}, String(shelf.waiting)) : null)));
  const racks = shelves.map((shelf) => {
    const counted = shelf.settings['count-new'];
    const feeds = shelf.feeds.length === 1 ? '1 feed' : `${shelf.feeds.length} feeds`;
    const says = !shelf.feeds.length ? 'Nothing on this shelf yet' : !counted ? feeds
      : shelf.waiting ? (shelf.feeds.length === 1 ? `1 feed · ${shelf.waiting} waiting` : `${shelf.waiting} waiting`) : 'Nothing new';
    const next = shelf.next;
    return h('section', { class: 'rack', id: `rack-${shelf.id}`, 'data-hue': hueOf(shelf.id) },
      // The tray: covers standing in it, and a place to put another.
      h('div', { class: 'tray' }, h('div', { class: 'covers' },
        ...shelf.feeds.map((feed) => h('button', {
          class: 'cover',
          'aria-label': counted && feed.waiting ? `${feed.title}, ${feed.waiting} waiting` : feed.title,
          onclick: () => show({ feed: feed.id }),
        },
          h('span', { class: 'tile' }, art(feed.id, feed.title), counted && feed.waiting ? h('span', { class: 'count' }, String(feed.waiting)) : null),
          h('span', { class: 'title', dir: 'auto' }, feed.title))),
        h('button', { class: 'cover add', 'aria-label': `Find something for ${shelf.name}`, onclick: () => { state.view = { shelf: shelf.id }; show({ discover: true }); } },
          h('span', { class: 'tile' }, icon('plus')), h('span', { class: 'title' }, 'Add feed')))),
      // The lip of the shelf, in its colour: the way in to all of it.
      h('button', { class: 'bar', onclick: () => show({ shelf: shelf.id }) },
        h('span', { class: 'name' }, h('b', { dir: 'auto' }, shelf.name), h('span', {}, says)), icon('chevron')),
      next ? h('button', { class: 'next', 'aria-label': `Next on ${shelf.name}: ${next.title}`, onclick: async () => { await show({ shelf: shelf.id }); openEntry(next.key); } },
        h('i', {}, 'Next'), h('span', { dir: 'auto' }, next.title), next.seconds ? h('time', {}, length(next.seconds)) : null) : null);
  });
  const kept = state.scrap.clips.length;
  const row = (cls, mark, name, count, says, view) => h('button', { class: `bar plain ${cls}`, onclick: () => show(view) },
    h('span', { class: 'mark' }, icon(mark)),
    h('span', { class: 'name' }, h('span', {}, h('b', {}, name), count ? h('i', {}, count) : null), h('span', {}, says)),
    icon('chevron'));
  home.replaceChildren(glance, ...racks, h('div', { class: 'places' },
    row('scrapbook', 'clip', 'Scrapbook', kept ? (kept === 1 ? '1 clip' : `${kept} clips`) : null, 'What you cut out and keep', { scrapbook: true, heading: null }),
    row('discover', 'search', 'Discover', null, 'Find something to follow', { discover: true })));
}

function drawSideMenu(open) {
  if (open) document.body.dataset.menu = '';
  else delete document.body.dataset.menu;
  $('menu').setAttribute('aria-expanded', String(open));
  $('shade').hidden = !open;
}
function sideMenu(open) {
  drawSideMenu(open);
  if (open) overOpened();
  else overClosed();
}
$('menu').append(icon('menu'));
$('menu').onclick = () => sideMenu(true);
$('shade').onclick = () => sideMenu(false);
$('home-follow').append(icon('search'));
$('home-follow').onclick = () => show({ discover: true });
document.addEventListener('keydown', (ev) => { if (ev.key === 'Escape' && 'menu' in document.body.dataset) sideMenu(false); });

const allFeeds = () => state.overview.shelves.flatMap((s) => s.feeds.map((f) => ({ ...f, shelf: s.id })));

async function show(view) {
  drawSideMenu(false); // the step it took in the history becomes the list's
  const from = state.view;
  if (from.shelf || from.feed) state.was = { shelf: from.shelf ?? allFeeds().find((f) => f.id === from.feed)?.shelf };
  if (view.discover) {
    ways = null;
    drawFound(null);
  } else if (from.discover) {
    $('entry-body').replaceChildren(h('p', { class: 'note' }, NOTHING_OPEN));
  }
  state.view = view;
  state.everything = false;
  state.find = '';
  $('find').hidden = true;
  state.limit = 200;
  drawShelves();
  await loadList();
  pane('list');
  // In a wide window the open index is there to begin with.
  if (view.discover && ways?.address && matchMedia('(min-width: 861px)').matches) drawFound({ list: ways.address, trail: [] });
}

async function loadList() {
  if (state.view.discover) return drawList();
  if (state.view.scrapbook) {
    state.scrap = await call('clips');
    return drawList();
  }
  try {
    state.list = await call('entries', { ...state.view, everything: state.everything, limit: state.limit, find: state.find || undefined });
  } catch (e) {
    // The shelf or feed has gone, perhaps removed on another device.
    state.view = { shelf: 'news' };
    state.list = await call('entries', { shelf: 'news', limit: state.limit });
  }
  drawList();
}

// ---- The scrapbook (SPEC.md §5): one stream, newest first --------------

const clipTitle = (c) => (c.sound ? c.note || `A bit of ${c.title}` : c.passage);

function clipsShown() {
  const heading = state.view.heading ?? null;
  return state.scrap.clips.filter((c) => (heading === null ? true : heading === '' ? !c.headings.length : c.headings.includes(heading)));
}

function drawScrapbook() {
  const { clips, headings } = state.scrap;
  // A heading that has gone, with its last clip, falls back to everything.
  if (state.view.heading && !headings.some((x) => x.name === state.view.heading)) state.view.heading = null;
  const shown = clipsShown();
  $('list-heading').textContent = 'Scrapbook';
  $('list-sub').textContent = clips.length ? `${clips.length} kept` : '';
  $('list-tools').replaceChildren();
  $('about-art').replaceChildren();
  $('list-note').textContent = '';
  document.querySelector('#list > .toggle')?.remove();
  const chip = (label, count, value) => h('button', {
    class: 'chip',
    'aria-pressed': String((state.view.heading ?? null) === value),
    onclick: () => { state.view = { scrapbook: true, heading: value }; drawList(); },
  }, h('span', { dir: 'auto' }, label), h('i', {}, String(count)));
  const bare = clips.filter((c) => !c.headings.length).length;
  const sound = shown.filter((c) => c.sound && c.audioAddress);
  const about = $('about');
  about.replaceChildren(...[
    headings.length ? h('div', { class: 'chips', role: 'group', 'aria-label': 'Headings' },
      chip('Everything', clips.length, null),
      ...headings.map((x) => chip(x.name, x.count, x.name)),
      bare ? chip('No heading', bare, '') : null) : null,
    sound.length > 1 ? h('div', { class: 'tools' }, h('button', { class: 'primary', title: 'One after another, then round again', onclick: () => playClip(sound[0], sound) },
      icon('play'), `Play these ${sound.length}`)) : null,
  ].filter(Boolean));
  about.hidden = !about.children.length;
  const list = $('entries');
  list.replaceChildren();
  if (!clips.length) {
    list.append(h('p', { class: 'note' }, 'Nothing is kept yet. While something plays, press Keep the last 30 s. In an article, select some words and press Keep.'));
  }
  for (const c of shown) list.append(clipRow(c));
}

function clipRow(c, inEntry = false) {
  const playingThis = player.clip?.id === c.id;
  const on = playingThis && !audio.paused;
  const meta = h('span', { class: 'meta', dir: 'auto' },
    [inEntry ? null : c.title, c.sound ? `${clock(c.from)} to ${clock(c.to)}` : null, inEntry ? null : day(c.made)].filter(Boolean).join(' · '));
  for (const heading of c.headings) meta.append(' ', h('b', { dir: 'auto' }, heading));
  return h('li', {
    class: `clip${c.sound ? '' : ' passage'}`,
    tabIndex: 0,
    'data-clip': c.id,
    'aria-current': state.clip?.id === c.id,
    onclick: () => openClip(c.id),
    onkeydown: (ev) => { if (ev.key === 'Enter' && ev.target === ev.currentTarget) openClip(c.id); },
  },
    inEntry ? null : art(c.feed, c.feedTitle),
    h('div', { class: 'what' },
      h('span', { class: 'title', dir: 'auto' }, clipTitle(c)),
      !c.sound && c.note ? h('span', { class: 'mine', dir: 'auto' }, c.note) : null,
      meta),
    c.sound ? h('button', {
      class: `round play${on ? ' on' : ''}`,
      'aria-label': on ? `Pause clip ${clipTitle(c)}` : `Play clip ${clipTitle(c)}`,
      onclick: (ev) => { ev.stopPropagation(); playingThis ? toggle() : playClip(c); },
    }, icon(on ? 'pause' : 'play')) : null,
  );
}

function openClip(id) {
  const clip = state.scrap.clips.find((c) => c.id === id);
  if (!clip) return;
  state.clip = clip;
  state.open = null;
  state.entryMenu = null;
  const fresh = $('entry-body').dataset.key !== `clip:${clip.id}`;
  drawEntry();
  drawList();
  pane('entry');
  // At its top, as an entry is (see openEntry).
  if (fresh) $('entry').scrollTop = 0;
}

// After anything about clips changes: the scrapbook, the clip or entry
// that is open, and the player's line.
async function refreshClips() {
  state.scrap = await call('clips');
  if (state.clip) state.clip = state.scrap.clips.find((c) => c.id === state.clip.id) ?? null;
  if (state.open) state.open = await call('entry', { key: state.open.key }).catch(() => state.open);
  if (player.entry && !player.entry.clip) {
    player.entry.clips = state.scrap.clips.filter((c) => c.entry === player.entry.key);
    player.bands = null;
  }
  drawShelves();
  drawList();
  drawEntry();
  drawPlayer();
}

/// The headings to put something under: those in use, pressed or not, and
/// a box for a new one. `chosen` is changed in place; `changed` is told.
function headingPicker(chosen, changed = () => {}) {
  const box = h('div', { class: 'chips headings', role: 'group', 'aria-label': 'Headings' });
  const draw = () => {
    const all = [...new Set([...state.scrap.headings.map((x) => x.name), ...chosen])];
    const add = h('input', { type: 'text', 'aria-label': 'A new heading', placeholder: all.length ? 'Another heading' : 'A heading, if you like', size: 14 });
    const take = () => {
      const name = add.value.trim().replace(/\s+/g, ' ');
      if (!name) return false;
      if (!chosen.some((x) => x.toLowerCase() === name.toLowerCase())) chosen.push(name);
      draw();
      changed();
      box.querySelector('input').focus();
      return true;
    };
    // Enter in the box adds the heading; it does not send the whole form.
    add.onkeydown = (ev) => { if (ev.key === 'Enter' && add.value.trim()) { ev.preventDefault(); take(); } };
    add.onblur = () => { take(); };
    box.replaceChildren(
      ...all.map((name) => h('button', {
        type: 'button', class: 'chip', dir: 'auto', 'aria-pressed': String(chosen.includes(name)),
        onclick: () => {
          if (chosen.includes(name)) chosen.splice(chosen.indexOf(name), 1);
          else chosen.push(name);
          draw();
          changed();
        },
      }, name)),
      add);
  };
  draw();
  return box;
}

function drawClip() {
  const c = state.clip;
  const body = $('entry-body');
  const playingThis = player.clip?.id === c.id;
  const on = playingThis && !audio.paused;
  const save = async (command, args) => {
    try {
      await call(command, { id: c.id, ...args });
      await refreshClips();
    } catch (err) {
      trouble(err);
    }
  };
  const note = h('textarea', { 'aria-label': 'Your note', rows: 3, dir: 'auto', placeholder: 'A note of your own', onchange: () => save('clip_note', { note: note.value }) }, c.note);
  const chosen = [...c.headings];
  const nudge = (label, from, to) => h('button', { type: 'button', class: 'round small', 'aria-label': label, onclick: () => save('clip_trim', { from: c.from + from, to: c.to + to }) }, label.includes('earlier') ? '−' : '+');
  const parts = [
    h('p', { class: 'meta' }, art(c.feed, c.feedTitle, 'tiny'), h('strong', { dir: 'auto' }, c.feedTitle), h('span', {}, `kept ${day(c.made).replace('Today', 'today').replace('Yesterday', 'yesterday')}`)),
    h('h2', { dir: 'auto' }, c.sound ? c.note || `A bit of ${c.title}` : c.title),
    c.sound ? h('p', { class: 'state plain' }, h('span', {}, `${clock(c.to - c.from)} long`),
      h('span', {}, c.own ? 'Stands alone, and plays without the episode' : c.audioAddress ? 'Plays from the episode, which is kept for it' : 'The episode it plays from is not to be had')) : null,
    h('div', { class: 'actions' },
      c.sound ? h('button', { class: 'primary', disabled: !c.audioAddress, onclick: () => (playingThis ? toggle() : playClip(c)) }, icon(on ? 'pause' : 'play'), on ? 'Pause' : 'Play') : null,
      c.entryHere ? h('button', { title: 'Open what this was cut from, at this place', onclick: () => goToSource(c) }, icon('out'), 'Go there') : null,
      h('button', { class: 'quiet', onclick: () => removeClip(c) }, 'Take out of the scrapbook')),
    c.sound ? null : h('blockquote', { class: 'kept', dir: 'auto' }, c.passage),
    h('label', { class: 'field' }, h('span', {}, 'Your note'), note),
    h('div', { class: 'field' }, h('span', {}, 'Under'), headingPicker(chosen, () => save('clip_headings', { headings: chosen }))),
    c.sound ? h('div', { class: 'field' }, h('span', {}, 'Cut from'),
      h('div', { class: 'trim' },
        h('span', { class: 'end' }, nudge('Start a second earlier', -1, 0), h('b', {}, clock(c.from)), nudge('Start a second later', 1, 0)),
        h('span', { dir: 'auto' }, c.title),
        h('span', { class: 'end' }, nudge('End a second earlier', 0, -1), h('b', {}, clock(c.to)), nudge('End a second later', 0, 1)))) : null,
  ];
  const same = body.dataset.key === `clip:${c.id}`;
  const place = $('entry').scrollTop;
  const typing = same && document.activeElement?.closest?.('#entry-body .headings input');
  body.dataset.key = `clip:${c.id}`;
  body.replaceChildren(...parts.filter(Boolean));
  $('entry').scrollTop = same ? place : 0;
  if (typing) body.querySelector('.headings input')?.focus();
}

async function goToSource(c) {
  await show(allFeeds().some((f) => f.id === c.feed) ? { feed: c.feed } : { shelf: 'news' });
  await openEntry(c.entry);
  if (c.sound) await play(c.entry, c.from);
}

function removeClip(c) {
  dialog(h('form', {
    onsubmit: async (ev) => {
      ev.preventDefault();
      closeDialog();
      try {
        await call('clip_remove', { id: c.id });
        if (player.clip?.id === c.id) audio.pause();
        state.clip = null;
        await refreshClips();
        pane('list');
      } catch (err) {
        trouble(err);
      }
    },
  },
    h('h3', {}, 'Take this out of the scrapbook?'),
    h('p', { class: 'note' }, c.sound ? 'Its note goes with it, and its own audio if it has any. The episode it came from is not touched.' : 'Its note goes with it. The article it came from is not touched.'),
    h('div', { class: 'buttons' }, h('button', { type: 'button', onclick: closeDialog }, 'Leave it'), h('button', { class: 'primary', type: 'submit' }, 'Take it out'))));
}

/// Ask for a note and headings, then keep a clip. `what` shows what is
/// being kept; `args` gives the rest of what the shell needs when asked.
function keepDialog(heading, what, args) {
  const note = h('input', { type: 'text', dir: 'auto', placeholder: 'If you like' });
  const chosen = [];
  const problem = h('p', { class: 'problem', role: 'alert' });
  dialog(h('form', {
    class: 'keeping',
    onsubmit: async (ev) => {
      ev.preventDefault();
      try {
        await call('clip_keep', { ...args(), note: note.value, headings: chosen });
        closeDialog();
        notice('Kept in the scrapbook.');
        await refreshClips();
      } catch (err) {
        problem.textContent = `${String(err).replace(/^./, (c) => c.toUpperCase())}.`;
      }
    },
  },
    h('h3', {}, heading),
    what,
    h('label', { class: 'wide' }, 'A note', note),
    h('div', { class: 'wide' }, h('span', {}, 'Under'), headingPicker(chosen)),
    problem,
    h('div', { class: 'buttons' }, h('button', { type: 'button', onclick: closeDialog }, 'Cancel'), h('button', { class: 'primary', type: 'submit' }, 'Keep'))));
  note.focus();
}

// Keeping a passage: select the words, and Keep is offered beside them.
function passageChosen() {
  const sel = document.getSelection();
  if (!state.open || !sel || sel.isCollapsed || !sel.rangeCount) return null;
  const words = document.querySelector('#entry-body .words');
  if (!words || !words.contains(sel.anchorNode) || !words.contains(sel.focusNode)) return null;
  const text = sel.toString().replace(/\s+/g, ' ').trim();
  return text.length >= 2 ? { text, box: sel.getRangeAt(0).getBoundingClientRect() } : null;
}
document.addEventListener('selectionchange', () => {
  const chosen = passageChosen();
  const button = $('keep-passage');
  button.hidden = !chosen;
  if (!chosen) return;
  button.style.top = `${Math.max(8, chosen.box.top - 46)}px`;
  button.style.left = `${Math.min(window.innerWidth - 110, Math.max(8, chosen.box.left + chosen.box.width / 2 - 45))}px`;
});
$('keep-passage').prepend(icon('clip'));
// Pressing it must not lose the selection it is about.
$('keep-passage').onmousedown = (ev) => ev.preventDefault();
$('keep-passage').onclick = () => {
  const chosen = passageChosen();
  const e = state.open;
  if (!chosen || !e) return;
  document.getSelection().removeAllRanges();
  keepDialog('Keep this passage', h('blockquote', { class: 'kept', dir: 'auto' }, chosen.text), () => ({ key: e.key, passage: chosen.text }));
};

/// Mark in an article a passage that was kept from it. Spaces in the page
/// are not the spaces in the passage, so both are read with runs of space
/// as one. A passage that cannot be found again is simply not marked.
function markPassage(root, passage) {
  const at = []; // for each letter of the page read that way: its text node and place in it
  let text = '';
  let space = true;
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT);
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const s = node.nodeValue;
    for (let k = 0; k < s.length; k++) {
      const blank = /\s/.test(s[k]);
      if (blank && space) continue;
      space = blank;
      text += blank ? ' ' : s[k];
      at.push([node, k]);
    }
  }
  const start = text.indexOf(passage);
  if (start < 0) return;
  const [first, from] = at[start];
  const [last, to] = at[start + passage.length - 1];
  const nodes = [...new Set(at.slice(start, start + passage.length).map(([node]) => node))];
  // Last first, so that splitting one text node does not move the others.
  for (const node of nodes.reverse()) {
    const range = document.createRange();
    range.setStart(node, node === first ? from : 0);
    range.setEnd(node, node === last ? to + 1 : node.nodeValue.length);
    if (range.toString().trim()) range.surroundContents(document.createElement('mark'));
  }
}

const ORDER_WORDS = { newest: 'newest first', oldest: 'oldest first' };

function drawList() {
  $('discover').hidden = !state.view.discover;
  $('entries').hidden = Boolean(state.view.discover);
  if (state.view.discover) return drawDiscover();
  if (state.view.scrapbook) return drawScrapbook();
  const { heading, shelf, entries, total } = state.list;
  const groups = state.list.groups ?? null;
  $('list-heading').textContent = heading;
  const tools = $('list-tools');
  tools.replaceChildren();
  const goes = shelf.settings.finished !== 'stays';
  const feed = state.view.feed && allFeeds().find((f) => f.id === state.view.feed);
  const about = $('about');
  $('about-art').replaceChildren();
  if (feed) {
    // The feed's own page: its cover, what it says about itself, and
    // where it is kept.
    $('about-art').append(art(feed.id, feed.title, 'big'));
    $('list-sub').textContent = feed.author ?? '';
    const words = feed.about ? h('p', { dir: 'auto', title: 'Show all of it', onclick: () => words.classList.toggle('all') }, feed.about) : null;
    about.replaceChildren(...[
      words,
      h('div', { class: 'tools' },
        h('select', { 'aria-label': 'Shelf', title: 'The shelf this is on', onchange: (e) => moveFeed(feed, e.target.value) },
          ...state.overview.shelves.map((s) => h('option', { value: s.id, selected: s.id === feed.shelf }, `On ${s.name}`))),
        h('select', {
          'aria-label': 'Articles',
          title: 'Many feeds carry only the opening of each article. The whole of each can be fetched from the site, which tells the site as visiting it would.',
          onchange: async (e) => {
            try {
              await call('feed_whole', { feed: feed.id, value: e.target.value === 'whole' });
              await refreshAfterChange(state.open?.key);
            } catch (err) {
              trouble(err);
            }
          },
        },
          h('option', { value: 'feed', selected: !feed.whole }, 'Articles as the feed gives them'),
          h('option', { value: 'whole', selected: feed.whole }, 'Articles whole, from the site')),
        feed.site ? h('button', { onclick: () => openLink(feed.site) }, icon('out'), 'Its site') : null,
        h('button', { class: 'quiet', onclick: () => unfollow(feed) }, 'Stop following')),
    ].filter(Boolean));
    about.hidden = false;
  } else {
    const waiting = state.overview.shelves.find((x) => x.id === shelf.id)?.waiting ?? 0;
    const count = goes && !state.everything ? (waiting ? `${waiting} new` : '') : `${total} in all`;
    $('list-sub').textContent = [groups ? null : count, groups ? 'by feed' : null, ORDER_WORDS[shelf.settings.order]].filter(Boolean).join(' · ');
    about.hidden = true;
    about.replaceChildren();
    tools.append(h('button', { class: 'round', 'aria-label': 'Shelf settings', title: 'How this shelf treats things', onclick: () => shelfSettings(shelf) }, icon('sliders')));
  }
  $('list-note').textContent = feed?.problem ? `The last fetch failed: ${feed.problem}.` : '';
  // Finding by name, in this feed or on this shelf (SPEC.md §4.2).
  const finding = Boolean(state.find);
  tools.prepend(h('button', {
    class: 'round',
    id: 'find-open',
    'aria-label': `Find in ${state.list.heading}`,
    title: 'Find something here by name',
    'aria-expanded': String(!$('find').hidden),
    onclick: () => ($('find').hidden ? openFind() : closeFind()),
  }, icon('search')));
  $('find-box').placeholder = `Find in ${state.list.heading}`;
  $('find-box').setAttribute('aria-label', `Find in ${state.list.heading}`);
  if (finding) $('list-sub').textContent = `${total === 0 ? 'nothing' : total === 1 ? 'one' : total} found, older and finished too`;
  document.querySelector('#list > .toggle')?.remove();
  if (goes && !groups && !finding) {
    $('entries').before(h('button', {
      class: 'toggle',
      'aria-pressed': String(state.everything),
      onclick: async () => { state.everything = !state.everything; await loadList(); },
    }, state.everything ? 'Hide older and finished' : 'Show older and finished'));
  }

  const list = $('entries');
  list.replaceChildren();
  if (!entries.length) {
    list.append(h('p', { class: 'note' },
      allFeeds().length === 0 ? 'Nothing is followed yet. Discover, in the menu, is where to find a podcast or a site to follow.'
        : finding ? 'Nothing here has those words. Everything Foolscap holds of this was looked through, older and finished too.'
        : goes && !state.everything ? 'Nothing new here.' : 'Nothing here yet.'));
  }
  if (groups) {
    list.classList.add('by-feed');
    if (!groups.length) list.append(h('p', { class: 'note' }, 'Nothing here yet.'));
    // What is pinned is being worked on: it stays at the top, as in a list.
    for (const e of entries.filter((x) => x.pinned)) list.append(row(e, true));
    for (const g of groups) {
      // One pane for each feed, made as a shelf is on the phone's first
      // screen: its cover and what it says of itself, its name on the
      // lip with how many wait, and what is next along the bottom.
      const open = () => show({ feed: g.feed });
      const about = allFeeds().find((f) => f.id === g.feed)?.about;
      const next = g.next;
      const playingThis = next && player.entry?.key === next.key;
      const on = playingThis && !audio.paused;
      list.append(h('li', { class: 'pane', 'data-feed': g.feed },
        h('button', { class: 'pane-top', tabIndex: -1, 'aria-hidden': 'true', onclick: open },
          art(g.feed, g.title), h('span', { class: 'about', dir: 'auto' }, about || g.title)),
        h('button', { class: 'pane-bar', 'aria-label': `${g.title}: all of it`, onclick: open },
          h('b', { dir: 'auto' }, g.title),
          h('span', {}, g.waiting ? `${g.waiting} waiting` : 'nothing waiting'), icon('into')),
        next ? h('div', { class: 'pane-next', 'data-key': next.key },
          h('button', { class: 'what', 'aria-label': `Next from ${g.title}: ${next.title}`, onclick: () => openEntry(next.key) },
            h('i', {}, 'Next'), h('span', { class: 'title', dir: 'auto' }, next.title),
            next.audio && next.seconds ? h('time', {}, length(next.seconds)) : null, downloadMark(next)),
          next.audio ? h('button', {
            class: `round play${on ? ' on' : ''}`,
            'aria-label': on ? `Pause ${next.title}` : `Play ${next.title}`,
            onclick: () => (playingThis ? toggle() : play(next.key)),
          }, icon(on ? 'pause' : 'play')) : null) : null));
    }
    return;
  }
  list.classList.remove('by-feed');
  for (const e of entries) list.append(row(e, !feed));
  if (total > entries.length) {
    list.append(h('li', { class: 'more', onclick: async () => { state.limit += 300; await loadList(); } },
      `Show more (${total - entries.length} further)`));
  }
}

function row(e, withFeed) {
  const playingThis = player.entry?.key === e.key;
  const on = playingThis && !audio.paused;
  const meta = h('span', { class: 'meta', dir: 'auto' },
    [withFeed && e.feedTitle, day(e.published), e.audio ? length(e.seconds) : null].filter(Boolean).join(' · '));
  if (e.times > 1) meta.append(' ', h('b', {}, `${e.audio ? 'heard' : 'read'} ${times(e.times)}`));
  if (e.kept) meta.append(' ', h('b', {}, 'kept'));
  if (inLine(e.key)) meta.append(' ', h('b', {}, 'up next'));
  meta.append(downloadMark(e));
  if (e.pinned) meta.prepend(h('span', { class: 'pinned', role: 'img', 'aria-label': 'Pinned', title: 'Pinned to the top of its shelf' }, icon('pin')), ' ');
  const what = h('div', { class: 'what' }, h('span', { class: 'title', dir: 'auto' }, e.title), meta);
  if (e.audio && !e.done && e.position > 0 && e.seconds) {
    const bar = h('i');
    bar.style.width = `${Math.min(100, (e.position / e.seconds) * 100)}%`;
    what.append(h('span', { class: 'progress' }, bar));
  }
  return h('li', {
    // What was there before the feed was followed is out of the way only
    // where finished things go; where they stay, it is all to be had.
    class: [e.done || (e.before && state.list.shelf.settings.finished !== 'stays') ? 'done' : '', e.pinned ? 'pin' : ''].join(' ').trim(),
    tabIndex: 0,
    'data-key': e.key,
    'aria-current': state.open?.key === e.key,
    onclick: () => openEntry(e.key),
    onkeydown: (ev) => { if (ev.key === 'Enter' && ev.target === ev.currentTarget) openEntry(e.key); },
    oncontextmenu: e.audio ? (ev) => rowMenu(ev, e) : null,
  },
    withFeed ? art(e.feed, e.feedTitle) : null,
    what,
    e.audio ? h('button', {
      class: `round play${on ? ' on' : ''}`,
      'aria-label': on ? `Pause ${e.title}` : `Play ${e.title}`,
      onclick: (ev) => { ev.stopPropagation(); playingThis ? toggle() : play(e.key); },
    }, icon(on ? 'pause' : 'play')) : h('span', { class: 'unread' }),
  );
}

// ---- Downloads ---------------------------------------------------------

// What the work behind the scenes is doing, as last heard.
const behind = { changed: null, downloading: null, noRoom: false };

const megabytes = (bytes) => (bytes >= 1e9 ? `${(bytes / 1e9).toFixed(1)} GB` : `${Math.max(1, Math.round(bytes / 1e6))} MB`);
/// The quiet line under an entry's title: what is so, in words. Pressing it
/// opens the menu of what can be done about it.
function stateLine(e, verb) {
  const coming = downloadWords(e.key);
  const parts = [];
  if (e.downloaded) parts.push(h('span', { class: 'here' }, icon('held'), 'On this device'));
  else if (coming) parts.push(h('span', { 'data-dl-button': e.key }, coming));
  else if (e.stuck) parts.push(h('span', {}, 'Could not be downloaded yet: it will be tried again'));
  else if (e.asked) parts.push(h('span', {}, behind.noRoom ? 'No room to download' : 'Waiting to download'));
  if (state.fetchingWhole === e.key) parts.push(h('span', {}, 'Fetching the whole article'));
  else if (e.whole) parts.push(h('span', {}, 'Whole article, fetched from its site'));
  const last = readBefore?.key === e.key ? readBefore.at : e.lastFinished;
  if (e.times) parts.push(h('span', { class: 'heard' }, `${verb} ${times(e.times)}, last ${day(last).replace('Today', 'today')}`));
  else if (e.done) parts.push(h('span', {}, 'Finished'));
  if (!parts.length) return null;
  return h('p', { class: 'state', title: 'What can be done about this', onclick: (ev) => { ev.stopPropagation(); entryMenu(state.entryMenu !== e.key); } }, ...parts);
}

// ---- Up next (SPEC.md §4.1): a line of your own ------------------------

const inLine = (key) => state.line.entries.some((x) => x.key === key);

async function lineDo(command, args) {
  try {
    await call(command, args);
    await refreshAfterChange(state.open?.key);
    tellAfter();
    if ($('dialog').open && $('dialog').querySelector('.line')) openLine();
  } catch (err) {
    trouble(err);
  }
}

/// The choices about the line for one thing with sound.
function lineButtons(e) {
  if (!e.audio) return [];
  if (inLine(e.key)) return [h('button', { onclick: () => lineDo('line_remove', { key: e.key }) }, icon('cross'), 'Take out of up next')];
  return [
    h('button', { onclick: () => lineDo('line_next', { key: e.key }) }, icon('line'), 'Play next'),
    h('button', { onclick: () => lineDo('line_last', { key: e.key }) }, icon('line'), 'Play last'),
  ];
}

// The same choices from a row: the right mouse button, or a long press.
function rowMenu(ev, e) {
  ev.preventDefault();
  const menu = $('row-menu');
  menu.replaceChildren(h('button', { onclick: () => play(e.key) }, icon('play'), 'Play now'), ...lineButtons(e));
  menu.hidden = false;
  menu.style.left = `${Math.max(8, Math.min(ev.clientX, window.innerWidth - 230))}px`;
  menu.style.top = `${Math.max(8, Math.min(ev.clientY, window.innerHeight - 160))}px`;
  menu.querySelector('button').focus();
}
const shutRowMenu = () => { $('row-menu').hidden = true; };
document.addEventListener('click', shutRowMenu);
document.addEventListener('keydown', (ev) => { if (ev.key === 'Escape') shutRowMenu(); });
document.addEventListener('scroll', shutRowMenu, true);

function openLine() {
  const { entries, seconds } = state.line;
  const now = player.entry && !player.entry.clip ? player.entry : null;
  const move = (k, by) => {
    const keys = entries.map((x) => x.key);
    keys.splice(k + by, 0, ...keys.splice(k, 1));
    lineDo('line_order', { keys });
  };
  dialog(h('div', { class: 'line' },
    h('h3', {}, 'Up next'),
    entries.length
      ? h('p', { class: 'note' }, `${entries.length} to play${seconds >= 60 ? ` · ${length(Math.round(seconds))}` : ''}`)
      : h('p', { class: 'note' }, 'Nothing is lined up. Choose Play next or Play last on anything with sound, from its page or by pressing and holding its row.'),
    h('ol', {}, ...entries.map((e, k) => h('li', {},
      art(e.feed, e.feedTitle),
      h('button', { class: 'what', title: 'Play this now', 'aria-label': `Play ${e.title} now`, onclick: () => { closeDialog(); play(e.key); } },
        h('span', { class: 'title', dir: 'auto' }, e.title),
        h('span', { class: 'meta', dir: 'auto' }, [e.feedTitle, length(e.seconds)].filter(Boolean).join(' · '))),
      h('button', { class: 'round small', disabled: k === 0, 'aria-label': `Move ${e.title} up`, onclick: () => move(k, -1) }, icon('up')),
      h('button', { class: 'round small', disabled: k === entries.length - 1, 'aria-label': `Move ${e.title} down`, onclick: () => move(k, 1) }, icon('downward')),
      h('button', { class: 'round small', 'aria-label': `Take ${e.title} out`, onclick: () => lineDo('line_remove', { key: e.key }) }, icon('cross'))))),
    entries.length && now ? h('p', { class: 'note' }, `After these, ${now.shelfName} carries on as it would.`) : null,
    h('div', { class: 'buttons' },
      entries.length ? h('button', { type: 'button', onclick: () => lineDo('line_clear', {}) }, 'Clear') : null,
      h('button', { class: 'primary', type: 'button', onclick: closeDialog }, 'Done'))));
}

/// What plays when this one ends: the first in the line; with the line
/// empty, what its shelf says. Nothing, if set to stop at its end; and
/// set to stop after a few, no more than are left to go on to.
async function whatFollows(e) {
  if (!e || e.clip) return null;
  const left = player.sleep?.end;
  if (left === 1) return null;
  const within = (keys) => (left ? keys.slice(0, left - 1) : keys);
  const lined = state.line.entries.filter((x) => x.key !== e.key);
  if (lined.length) return { key: lined[0].key, line: within(lined.map((x) => x.key)) };
  if (e.settings.repeat === 'one') return { again: true };
  if (e.settings.repeat === 'feed') {
    // Asked of the shell, so that it holds whatever list is on show.
    const { keys } = await call('after', { key: e.key }).catch(() => ({ keys: [] }));
    return keys.length ? { key: keys[0], line: within(keys) } : null;
  }
  if (e.settings.repeat !== 'shelf') return null;
  const shelf = state.list?.entries ?? [];
  const next = shelf[shelf.findIndex((x) => x.key === e.key) + 1];
  return next?.audio && next.shelf === e.shelf ? { key: next.key, line: [next.key] } : null;
}

// A phone's player is told what follows ahead of time, so that it goes on
// with the screen off or the app gone.
async function tellAfter() {
  if (!audio.setAfter) return;
  const follows = await whatFollows(player.entry);
  if (!follows?.key) return audio.setAfter([], Boolean(follows?.again));
  try {
    const entries = await Promise.all(follows.line.slice(0, 5).map((key) => call('entry', { key })));
    audio.setAfter(entries.filter((e) => e.audioAddress).map((e) => ({
      url: e.audioFile ?? e.audioAddress, key: e.key, title: e.title, artist: e.feedTitle,
      position: Math.round((e.start ?? 0) * 1000), speed: e.settings.speed,
      a: e.settings['skip-back'] * 1000, b: e.settings['skip-forward'] * 1000,
    })), false);
  } catch (err) {
    audio.setAfter([], false);
  }
}

// The phone's player has gone on to the next by itself: record the one
// that finished and show the one now playing.
async function movedOn(from, to) {
  try {
    await call('done', { key: from });
    await call('line_remove', { key: to });
    audio.forgetLeft?.();
    player.entry = await call('entry', { key: to });
    player.clip = player.queue = player.bands = null;
    player.loopFrom = player.loopTo = null;
    oneHeard();
    drawPlayer();
    await refreshAfterChange(from);
    tellAfter();
  } catch (err) {
    note(`could not follow the player on: ${err}`);
  }
}

function entryMenu(open) {
  state.entryMenu = open ? state.open?.key : null;
  drawEntry();
  if (open) $('entry-menu')?.querySelector('button, select')?.focus();
}
document.addEventListener('click', (ev) => {
  if (state.entryMenu && !ev.target.closest('#entry-menu')) entryMenu(false);
});
document.addEventListener('keydown', (ev) => {
  if (ev.key === 'Escape' && state.entryMenu) entryMenu(false);
});

function downloadWords(key) {
  const d = behind.downloading;
  if (d?.key !== key) return null;
  return d.of ? `Downloading ${Math.floor((d.got / d.of) * 100)}%` : d.got ? `Downloading ${megabytes(d.got)}` : 'Downloading';
}

/// The small mark on a row: on this device, coming, or nothing.
function downloadMark(e) {
  const coming = downloadWords(e.key);
  const mark = h('span', { class: 'dl', 'data-dl': e.key });
  if (e.downloaded) mark.append(h('span', { class: 'held', role: 'img', 'aria-label': 'On this device', title: 'On this device: plays with no connection' }, icon('held')));
  else if (coming) mark.append(coming.toLowerCase());
  else if (e.stuck) mark.append('could not be downloaded yet');
  else if (e.asked) mark.append(behind.noRoom ? 'no room to download' : 'waiting to download');
  return mark;
}

/// The button on an entry for its download.
function downloadButton(e) {
  const coming = downloadWords(e.key);
  const ask = (command) => async () => {
    try {
      await call(command, { key: e.key });
      await refreshAfterChange(e.key);
    } catch (err) {
      trouble(err);
    }
  };
  if (e.downloaded) return h('button', { 'data-dl-button': e.key, title: e.audio ? 'It is on this device, and plays with no connection' : 'All of it is on this device: its words and its pictures', onclick: ask('download_remove') }, icon('held'), 'Remove download');
  if (coming || e.asked) return h('button', { 'data-dl-button': e.key, title: 'Stop, and leave it off this device', onclick: ask('download_remove') }, coming ?? (behind.noRoom ? 'No room to download' : 'Waiting to download'));
  return h('button', {
    'data-dl-button': e.key,
    title: e.audio ? 'Keep its audio on this device, to play with no connection' : 'Keep all of it on this device: its pictures, and the whole article where the feed gave only the opening',
    onclick: ask('download'),
  }, icon('down'), 'Download');
}

// Ask now and then what is going on behind the scenes. When something a
// screen shows has changed (new entries, a download arrived or went),
// draw again; while a download is under way, move its figures along.
async function watchBehind() {
  let now;
  try {
    now = await call('status');
  } catch (err) {
    return;
  }
  const first = behind.changed === null;
  const moved = now.changed !== behind.changed;
  Object.assign(behind, now);
  if (moved && !first) {
    await refreshAfterChange(state.open?.key);
  } else if (now.downloading) {
    const words = downloadWords(now.downloading.key);
    for (const mark of document.querySelectorAll(`[data-dl="${now.downloading.key}"]`)) mark.textContent = words.toLowerCase();
    for (const button of document.querySelectorAll(`[data-dl-button="${now.downloading.key}"]`)) button.textContent = words;
  }
}
setInterval(watchBehind, 1500);

// ---- One entry ---------------------------------------------------------

let readBefore = null;
async function openEntry(key) {
  let e;
  try {
    e = await call('entry', { key });
  } catch (err) {
    return trouble(err);
  }
  state.open = e;
  state.clip = null;
  // An article on a shelf where finished things go is finished by being
  // opened. It stays in the list, greyed, until the list is next loaded.
  // One already finished, opened again, is read once more. Only where
  // it was not the one already open: this is the person opening it.
  const again = !e.audio && e.done && $('entry-body').dataset.key !== e.key;
  // Opening it is itself a reading, so "last today" would always be
  // what it said. What is shown is when it was last read before this.
  readBefore = again && e.lastFinished ? { key: e.key, at: e.lastFinished } : readBefore?.key === e.key ? readBefore : null;
  if (!e.audio && ((!e.done && e.goesWhenFinished) || again)) {
    await call('done', { key });
    e = state.open = await call('entry', { key });
    const line = state.list?.entries.find((x) => x.key === key);
    if (line) Object.assign(line, { done: true, times: e.times });
    loadOverview();
  }
  const fresh = $('entry-body').dataset.key !== e.key;
  drawEntry();
  drawList();
  pane('entry');
  // On a phone the page was out of sight while it was drawn, and a page
  // out of sight cannot be moved: it would come back where the last
  // thing read was left. Put it at the top now that it can be seen.
  if (fresh) $('entry').scrollTop = 0;
  // In a feed set to whole articles, one that has not been fetched yet is
  // fetched on being opened. If there is no connection, the feed's own
  // words are what is shown.
  if (e.feedWhole && !e.whole && !e.audio && e.link) getWhole(e, true);
}

function drawEntry() {
  if (state.clip) return drawClip();
  const e = state.open;
  const body = $('entry-body');
  if (!e) return body.replaceChildren(h('p', { class: 'note' }, 'Choose something to read or hear.'));
  const playingThis = player.entry?.key === e.key;
  const on = playingThis && !audio.paused;
  const followed = allFeeds().some((f) => f.id === e.feed);
  const words = h('div', { class: 'words', dir: 'auto' });
  // Read into a template first: nothing in a template is fetched, so the
  // pictures can be held back before the words go on the page.
  const holder = document.createElement('template');
  holder.innerHTML = e.html; // made safe by the shell (shell/src/lib.rs, safe_html)
  const pictures = holdPictures(holder.content, e.picturesHeld ?? {});
  words.append(holder.content);
  for (const c of e.clips ?? []) if (!c.sound) markPassage(words, c.passage);
  // A link leaves the app, and says so.
  for (const a of words.querySelectorAll('a[href]')) a.title = 'Opens in your browser';
  words.addEventListener('click', (ev) => {
    const a = ev.target.closest('a[href]');
    if (!a) return;
    ev.preventDefault();
    openLink(a.href);
  });
  const picturesBar = pictures ? picturesChoice(e, words, pictures) : null;
  const verb = e.audio ? 'Heard' : 'Read';
  const menuOpen = state.entryMenu === e.key;
  // Parts that do not apply are null, and must not reach the page as words.
  const parts = [
    h('p', { class: 'meta' },
      art(e.feed, e.feedTitle, 'tiny'),
      followed ? h('button', { dir: 'auto', title: 'Everything from this', onclick: () => show({ feed: e.feed }) }, e.feedTitle)
        : h('span', { dir: 'auto' }, e.feedTitle),
      ...[day(e.published), e.audio ? length(e.seconds) : null].filter(Boolean).map((w) => h('span', {}, w))),
    h('h2', { dir: 'auto' }, e.title),
    h('p', { class: 'chips-line', 'data-hue': hueOf(e.shelf) }, h('span', { class: 'on-shelf', dir: 'auto' }, `${e.shelfName} shelf`)),
    stateLine(e, verb),
    h('div', { class: 'actions' },
      // Once it is the one in the player, the player's own button is the one to press.
      e.audio && !playingThis ? h('button', { class: 'primary', onclick: () => play(e.key) },
        icon('play'), e.start > 0 ? `Play from ${clock(e.start)}` : 'Play') : null,
      h('button', {
        'aria-pressed': String(e.pinned),
        title: e.pinned ? 'Let it go back to its place' : 'Keep it at the top of its shelf and on this device while you work on it',
        onclick: () => setPinned(e, !e.pinned),
      }, icon('pin'), e.pinned ? 'Unpin' : 'Pin'),
      h('button', { class: 'round', id: 'entry-more', 'aria-label': 'More for this', 'aria-expanded': String(menuOpen), onclick: (ev) => { ev.stopPropagation(); entryMenu(!menuOpen); } }, icon('more')),
      // Everything decided less often (SPEC.md §9.3).
      h('div', { class: 'menu', id: 'entry-menu', hidden: !menuOpen, onclick: (ev) => { if (ev.target.closest('button')) state.entryMenu = null; } },
        ...lineButtons(e),
        downloadButton(e),
        !e.audio && e.link && !e.whole ? wholeButton(e) : null,
        e.whole && !e.feedWhole ? h('button', { onclick: () => dropWhole(e) }, icon('page'), 'Show what the feed gave') : null,
        h('button', { onclick: () => setDone(e, !e.done) }, icon('check'), e.done ? 'Mark as new' : 'Mark as finished'),
        h('select', { 'aria-label': 'Keep on a shelf', onchange: (ev) => { state.entryMenu = null; keep(e, ev.target.value); } },
          h('option', { value: '', selected: !e.kept }, e.kept ? 'Put back with its feed' : 'Keep on a shelf…'),
          ...state.overview.shelves.map((s) => h('option', { value: s.id, selected: e.kept && s.id === e.shelf }, e.kept && s.id === e.shelf ? `Kept on ${s.name}` : s.name))),
        e.link ? h('button', { onclick: () => openLink(e.link) }, icon('out'), 'Open in browser') : null,
      ),
    ),
    e.clips?.length ? h('section', { class: 'kept-from' },
      h('h3', {}, `Kept from this · ${e.clips.length}`),
      h('ol', {}, ...e.clips.map((c) => clipRow(c, true)))) : null,
    picturesBar,
    words,
  ];
  // Drawn again for the same entry (a download arrived, say), the reader
  // keeps their place and any pictures they chose to see.
  const same = body.dataset.key === e.key;
  if (!same) delete body.dataset.shown;
  const place = $('entry').scrollTop;
  if (same && body.dataset.shown === e.key && pictures && e.settings.pictures !== 'show') {
    showPictures(words);
    parts.splice(parts.indexOf(picturesBar), 1);
  }
  body.dataset.key = e.key;
  body.replaceChildren(...parts.filter(Boolean));
  $('entry').scrollTop = same ? place : 0;
}

// Pictures are fetched from their own sites, which tells those sites the
// article was opened. So they are held back until the shelf, or the person,
// says to show them.
const PICTURE_ADDRESSES = ['src', 'srcset', 'poster'];

/// Take the addresses off everything that would fetch. Gives how many
/// pictures there are.
function holdPictures(content, onDevice) {
  for (const el of content.querySelectorAll('img, source, video, audio')) {
    // A picture kept on this device is shown from here: nobody is asked.
    const here = el.tagName === 'IMG' && onDevice[el.getAttribute('src')];
    if (here) {
      el.setAttribute('src', here);
      el.removeAttribute('srcset');
      el.dataset.here = '';
      continue;
    }
    for (const name of PICTURE_ADDRESSES) {
      if (el.hasAttribute(name)) {
        el.setAttribute(`data-held-${name}`, el.getAttribute(name));
        el.removeAttribute(name);
      }
    }
  }
  return content.querySelectorAll('img:not([data-here])').length;
}

function showPictures(words) {
  for (const el of words.querySelectorAll('img, source, video, audio')) {
    for (const name of PICTURE_ADDRESSES) {
      const held = el.getAttribute(`data-held-${name}`);
      if (held != null) {
        el.setAttribute(name, held);
        el.removeAttribute(`data-held-${name}`);
      }
    }
  }
}

/// The line above an article about its pictures: nothing if the shelf shows
/// them, a question if it asks, a quiet way to see them if it leaves them out.
function picturesChoice(e, words, count) {
  const rule = e.settings.pictures;
  if (rule === 'show') {
    showPictures(words);
    return null;
  }
  const bar = h('p', { class: 'pictures' });
  // Remembered for as long as this entry is open, so drawing it again
  // does not take the pictures away.
  const these = h('button', { onclick: () => { showPictures(words); bar.remove(); $('entry-body').dataset.shown = e.key; } }, count === 1 ? 'Show it' : 'Show them');
  const forShelf = (value) => async () => {
    try {
      await call('shelf_set', { shelf: e.shelf, setting: 'pictures', value });
      e.settings.pictures = value;
      await loadOverview();
      if (state.list?.shelf.id === e.shelf) state.list.shelf.settings.pictures = value;
      drawEntry();
    } catch (err) {
      trouble(err);
    }
  };
  const many = count === 1 ? 'One picture' : `${count} pictures`;
  if (rule === 'leave-out') {
    bar.append(`${many} left out. `, these);
  } else {
    bar.append(
      h('span', {}, `${many} not loaded. Loading pictures tells their sites you opened this.`),
      these,
      h('button', { onclick: forShelf('show') }, `Always on ${e.shelfName}`),
      h('button', { onclick: forShelf('leave-out') }, `Never on ${e.shelfName}`),
    );
  }
  return bar;
}

function openLink(address) {
  if (!/^https?:/i.test(address)) return;
  if (tauri) tauri.core.invoke('open_link', { address }).catch(trouble);
  else window.open(address, '_blank', 'noopener');
}

async function refreshAfterChange(key) {
  await Promise.all([loadOverview(), loadList()]);
  if (key && state.open?.key === key) {
    state.open = await call('entry', { key }).catch(() => null);
    drawEntry();
  }
}

async function setDone(e, done) {
  try {
    await call(done ? 'done' : 'new', { key: e.key });
    await refreshAfterChange(e.key);
  } catch (err) {
    trouble(err);
  }
}

/// Fetch the whole of an article from its site.
function wholeButton(e) {
  return h('button', {
    title: 'The feed may carry only the opening. This fetches the article from its site and keeps it here.',
    onclick: () => getWhole(e, false),
  }, icon('page'), 'Get the whole article');
}

async function getWhole(e, quiet) {
  state.fetchingWhole = e.key;
  if (state.open?.key === e.key) drawEntry();
  try {
    await call('whole', { key: e.key });
  } catch (err) {
    if (!quiet) notice(`${String(err).replace(/^./, (c) => c.toUpperCase())}.`);
  }
  state.fetchingWhole = null;
  if (state.open?.key === e.key) {
    state.open = await call('entry', { key: e.key }).catch(() => state.open);
    drawEntry();
  }
}

async function dropWhole(e) {
  try {
    await call('whole_remove', { key: e.key });
    await refreshAfterChange(e.key);
  } catch (err) {
    trouble(err);
  }
}

async function setPinned(e, pinned) {
  try {
    await call(pinned ? 'pin' : 'unpin', { key: e.key });
    await refreshAfterChange(e.key);
  } catch (err) {
    trouble(err);
  }
}

async function keep(e, shelf) {
  try {
    await (shelf ? call('keep', { key: e.key, shelf }) : call('unkeep', { key: e.key }));
    await refreshAfterChange(e.key);
  } catch (err) {
    trouble(err);
  }
}

// ---- The player --------------------------------------------------------

// The page's own player; on a phone, the phone's (phone-audio.js).
const audio = window.foolscapAudio ?? $('audio');
const player = { entry: null, loopFrom: null, loopTo: null, savedAt: 0, wantStart: 0, sleep: null };
const SPEEDS = [0.5, 0.6, 0.7, 0.8, 0.9, 1, 1.1, 1.2, 1.3, 1.5, 1.75, 2, 2.5, 3];

$('skip-back').append(icon('back'), h('span', { class: 'n', 'aria-hidden': 'true' }));
$('skip-forward').append(icon('forward'), h('span', { class: 'n', 'aria-hidden': 'true' }));
$('play').append(icon('play'));
$('loop-from').prepend(icon('loop'));
$('full-close').append(icon('down1'));
$('sleep-place').prepend(icon('moon'));

// The player opened full (SPEC.md §9.3): plain, with the cover leading, or
// working, with the notes on screen, for going over the same thing.
function openFull() {
  if (!player.entry || document.body.dataset.full) return;
  // One layout: what is playing, what was kept from it and its notes, then the controls.
  document.body.dataset.full = 'working';
  // Opened full, the speed sits beside the buttons that play.
  document.querySelector('#player .controls').prepend($('stepper'));
  overOpened();
  drawPlayer();
  $('full-close').focus();
}

function shutFull() {
  delete document.body.dataset.full;
  document.querySelector('#player .extras').prepend($('stepper'));
  drawPlayer();
}
function closeFull() {
  shutFull();
  overClosed();
}

function drawNotes() {
  const e = player.entry;
  const notes = $('now-notes');
  // The same parts as an entry's own page, in the same order: where it
  // is from, its title, what is so, what was kept from it, its words.
  const kept = e.clip ? [] : state.scrap.clips.filter((c) => c.sound && c.entry === e.key);
  const sign = `${e.key}|${e.title}|${Boolean(e.downloaded)}|${kept.map((c) => c.id).join(',')}`;
  if (notes.dataset.key === sign) return;
  const fresh = !notes.dataset.key?.startsWith(`${e.key}|`);
  notes.dataset.key = sign;
  const words = h('div', { class: 'words', dir: 'auto' });
  if (e.clip) {
    words.append(h('p', { dir: 'auto', class: player.clip.note ? '' : 'none' }, player.clip.note || 'No note on this yet.'));
  } else {
    // Made safe by the shell, like any words from a feed; pictures held back.
    const holder = document.createElement('template');
    holder.innerHTML = e.html ?? '';
    holdPictures(holder.content, e.picturesHeld ?? {});
    if (holder.content.textContent.trim()) words.append(holder.content);
    else words.append(h('p', { class: 'none' }, 'This episode came with no notes.'));
  }
  const place = notes.scrollTop;
  notes.replaceChildren(...[
    h('p', { class: 'meta' },
      art(e.feed, e.feedTitle, 'tiny'),
      h('strong', { dir: 'auto' }, e.feedTitle),
      ...[e.clip ? null : day(e.published), !e.clip && e.seconds ? length(e.seconds) : null].filter(Boolean).map((w) => h('span', {}, w))),
    h('h2', { dir: 'auto' }, e.title),
    h('p', { class: 'chips-line' }, h('span', { class: 'on-shelf', dir: 'auto' }, e.clip ? e.shelfName : `${e.shelfName} shelf`)),
    e.downloaded ? h('p', { class: 'state plain' }, h('span', { class: 'here' }, icon('held'), 'On this device')) : null,
    kept.length ? h('section', { class: 'kept-from' },
      h('h3', {}, `Kept from this · ${kept.length}`),
      h('ol', {}, ...kept.map((c) => h('li', { class: 'clip', tabIndex: 0, 'data-clip': c.id, onclick: () => playClip(c), onkeydown: (ev) => { if (ev.key === 'Enter') playClip(c); } },
        h('div', { class: 'what' },
          h('span', { class: 'title', dir: 'auto' }, clipTitle(c)),
          h('span', { class: 'meta', dir: 'auto' }, `${clock(c.from)} to ${clock(c.to)}`)),
        h('span', { class: 'round play', 'aria-hidden': 'true' }, icon('play')))))) : null,
    words,
  ].filter(Boolean));
  notes.scrollTop = fresh ? 0 : place;
}

// Sleep: stop by itself after a while, or after this episode or a few. For
// the one time; not a setting.
const SLEEP_FADE = 6; // seconds over which the sound falls away
// The episode choices count the episodes still to end: this one is the first.
const SLEEPS = [['5', '5 minutes'], ['15', '15 minutes'], ['30', '30 minutes'], ['45', '45 minutes'], ['60', 'An hour'], ['end', 'This episode'], ['end2', 'The next episode'], ['end3', '2 more episodes']];
const SLEEP_ENDS = { 1: ['Stops at the end', 'At end'], 2: ['Stops after the next', 'Next'], 3: ['Stops after 2 more', '2 more'] };
$('sleep').replaceChildren(
  h('option', { value: '' }, 'Sleep'),
  h('optgroup', { label: 'Stop playing after' }, ...SLEEPS.map(([value, label]) => h('option', { value }, label))),
);
$('sleep').onchange = () => {
  const value = $('sleep').value;
  audio.volume = 1;
  player.sleep = value === '' ? null : value.startsWith('end') ? { end: Number(value.slice(3)) || 1 } : { at: Date.now() + Number(value) * 60000 };
  audio.setSleep?.(player.sleep?.at ? Number(value) * 60000 : null);
  tellAfter();
  drawSleep();
};

function drawSleep() {
  const first = $('sleep').options[0];
  const sleep = player.sleep;
  if (!sleep) {
    first.textContent = 'Sleep';
    delete $('sleep').dataset.set;
    delete $('sleep-place').dataset.set;
  } else {
    first.textContent = 'Do not stop';
    $('sleep').dataset.set = '';
    $('sleep-place').dataset.set = '';
  }
  // While set, the choice itself says how long is left.
  const chosen = $('sleep').selectedOptions[0];
  for (const [value, label] of SLEEPS) {
    const option = $('sleep').querySelector(`option[value="${value}"]`);
    const left = sleep?.at != null && option === chosen ? Math.max(0, (sleep.at - Date.now()) / 1000) : null;
    option.textContent = left != null ? `Stops in ${clock(left)}` : sleep?.end && option === chosen ? SLEEP_ENDS[sleep.end][0] : label;
  }
  // The word shown is the choice's own, set in the middle like its neighbours.
  // Under its button there is room for a word or a time, not a sentence.
  $('sleep-word').textContent = sleep?.end ? SLEEP_ENDS[sleep.end][1] : sleep?.at != null ? clock(Math.max(0, (sleep.at - Date.now()) / 1000)) : 'Sleep';
  $('sleep').title = sleep ? 'Playing will stop by itself' : 'Stop playing by itself after a while';
}

/// One has played to its end and another goes on: where the sleep counts
/// episodes, there is one fewer to go.
function oneHeard() {
  if (!(player.sleep?.end > 1)) return;
  player.sleep.end -= 1;
  $('sleep').value = player.sleep.end === 1 ? 'end' : `end${player.sleep.end}`;
  drawSleep();
}

function sleepNow() {
  player.sleep = null;
  $('sleep').value = '';
  audio.setSleep?.(null);
  audio.pause();
  audio.volume = 1;
  drawSleep();
}

function watchSleep() {
  const sleep = player.sleep;
  if (sleep?.at == null) return;
  const left = (sleep.at - Date.now()) / 1000;
  if (left <= 0) return sleepNow();
  if (!audio.paused) audio.volume = Math.min(1, Math.max(0.05, left / SLEEP_FADE));
  drawSleep();
}
setInterval(watchSleep, 250);

function stepSpeed(by) {
  const options = [...$('speed').options].map((o) => o.value);
  const next = options[options.indexOf($('speed').value) + by];
  if (next == null) return;
  $('speed').value = next;
  $('speed').onchange();
}

async function play(key, at = null) {
  let e;
  try {
    e = await call('entry', { key });
  } catch (err) {
    return trouble(err);
  }
  if (!e.audioAddress) return;
  await savePosition();
  player.entry = e;
  player.clip = player.queue = player.bands = null;
  player.loopFrom = player.loopTo = null;
  player.wantStart = at ?? e.start;
  audio.src = e.audioAddress;
  audio.file = e.audioFile ?? null;
  audio.about = { key: e.key, title: e.title, artist: e.feedTitle, back: e.settings['skip-back'], forward: e.settings['skip-forward'] };
  if (at ?? e.start) audio.currentTime = at ?? e.start; // a phone's player starts there; the page's own is told again once it has loaded
  audio.playbackRate = e.settings.speed;
  $('player').hidden = false;
  document.body.dataset.playing = '';
  drawPlayer();
  // Whatever starts playing leaves the line.
  if (inLine(e.key)) {
    await call('line_remove', { key: e.key }).catch(() => {});
    state.line = await call('line').catch(() => state.line);
    drawPlayer();
    if (state.list) drawList();
  }
  try {
    await audio.play();
    tellAfter();
  } catch (err) {
    if (err.name !== 'AbortError') notice('That could not be played. The address may have moved, or you may be offline.');
  }
}

/// Play a clip: from its own audio once it has some, and from its place
/// in the episode until then. With `queue`, the clips play one after
/// another and round again; alone, a clip plays over and over.
async function playClip(clip, queue = null) {
  if (!clip.audioAddress) return notice('The episode this was cut from is not to be had, so it cannot be played.');
  await savePosition();
  const speed = player.clipSpeed ?? 1;
  player.clip = clip;
  player.queue = queue;
  player.bands = null;
  player.entry = {
    clip: true, key: `clip:${clip.id}`, title: clipTitle(clip), feed: clip.feed, feedTitle: clip.title,
    shelf: 'scrapbook', shelfName: 'Scrapbook', start: 0,
    settings: { speed, 'skip-back': 5, 'skip-forward': 5, repeat: 'one' },
  };
  player.loopFrom = clip.own ? null : clip.from;
  player.loopTo = clip.own ? null : clip.to;
  player.wantStart = clip.own ? 0 : clip.from;
  audio.src = clip.audioAddress;
  audio.file = clip.audioFile ?? null;
  audio.about = { key: '', title: clipTitle(clip), artist: clip.title, back: 5, forward: 5 };
  if (!clip.own) audio.currentTime = clip.from;
  audio.playbackRate = speed;
  $('player').hidden = false;
  document.body.dataset.playing = '';
  drawPlayer();
  try {
    await audio.play();
  } catch (err) {
    if (err.name !== 'AbortError') notice('That could not be played. The address may have moved, or you may be offline.');
  }
}

/// A clip has reached its end: the next of those being played, or the
/// same one again.
function clipOver() {
  const { clip, queue } = player;
  if (queue && queue.length > 1) {
    const here = queue.findIndex((c) => c.id === clip.id);
    return playClip(queue[(here + 1) % queue.length], queue);
  }
  audio.currentTime = clip.own ? 0 : clip.from;
  audio.play().catch(() => {});
}

async function keepLast() {
  const e = player.entry;
  if (!e || e.clip) return;
  const to = audio.currentTime;
  const from = Math.max(0, to - 30);
  try {
    const before = new Set(state.scrap.clips.map((c) => c.id));
    await call('clip_keep', { key: e.key, from, to, note: '', headings: [] });
    await refreshClips();
    // Said in the player, where the button is, with a way to take it back.
    const made = state.scrap.clips.find((c) => !before.has(c.id) && c.entry === e.key);
    const toast = $('clip-toast');
    toast.firstElementChild.textContent = `Kept ${clock(from)} to ${clock(to)} in the scrapbook.`;
    toast.hidden = false;
    clearTimeout(toast.timer);
    toast.timer = setTimeout(() => { toast.hidden = true; }, 7000);
    $('clip-undo').hidden = !made;
    $('clip-undo').onclick = async () => {
      toast.hidden = true;
      try {
        await call('clip_remove', { id: made.id });
        await refreshClips();
        notice('Taken back out of the scrapbook.');
      } catch (err) {
        trouble(err);
      }
    };
  } catch (err) {
    trouble(err);
  }
}

/// Keep the stretch being repeated, with its ends moved if need be.
function keepStretch() {
  const e = player.entry;
  if (!e || e.clip || player.loopTo == null) return;
  const said = h('b', {});
  const say = () => { said.textContent = `${clock(player.loopFrom)} to ${clock(player.loopTo)} · ${clock(player.loopTo - player.loopFrom)} long`; };
  const move = (label, from, to) => h('button', {
    type: 'button', class: 'round small', 'aria-label': label,
    onclick: () => {
      const total = audio.duration || Infinity;
      const next = [Math.max(0, player.loopFrom + from), Math.min(total, player.loopTo + to)];
      if (next[1] - next[0] < 1) return;
      [player.loopFrom, player.loopTo] = next;
      say();
      drawPlayer();
    },
  }, label.includes('earlier') ? '−' : '+');
  say();
  keepDialog('Keep this bit',
    h('div', { class: 'trim' },
      h('span', { class: 'end' }, move('Start a second earlier', -1, 0), move('Start a second later', 1, 0)),
      said,
      h('span', { class: 'end' }, move('End a second earlier', 0, -1), move('End a second later', 0, 1))),
    () => ({ key: e.key, from: player.loopFrom, to: player.loopTo }));
}

function toggle() {
  if (!player.entry) return;
  if (audio.paused) audio.play().catch(() => {});
  else audio.pause();
}

function skip(seconds) {
  if (!player.entry) return;
  audio.currentTime = Math.max(0, Math.min(audio.currentTime + seconds, (audio.duration || Infinity) - 0.25));
}

// On a phone the player outlives the app. When the app is opened, record
// where the player says it got to while the app was not there to be told,
// and if it is still on something, show that as playing.
async function takeUpPlaying() {
  if (!audio.adopt) return;
  try {
    const left = await audio.left();
    if (left) {
      // Those it finished and went on from, then where it is now.
      for (const key of left.done) await call('done', { key }).catch(() => {});
      // Those left part way for something chosen from a car's screen.
      for (const was of left.parted) {
        await call('position', { key: was.key, seconds: Math.round(was.position / 100) / 10 }).catch(() => {});
      }
      await call('position', { key: left.key, seconds: Math.round(left.seconds * 10) / 10 });
      if (left.ended) await call('done', { key: left.key });
      await call('line_remove', { key: left.key }).catch(() => {});
    }
    const key = await audio.adopt();
    if (!key) return left ? loadOverview() : undefined;
    player.entry = await call('entry', { key });
    player.clip = player.queue = player.bands = null;
    player.loopFrom = player.loopTo = null;
    player.wantStart = 0;
    $('player').hidden = false;
    document.body.dataset.playing = '';
    drawPlayer();
    if (left) await loadOverview();
    tellAfter();
  } catch (err) {
    note(`could not take up what was playing: ${err}`);
  }
}

// A phone's player repeats a stretch itself, so that it still does with
// the screen off. Clips played in turn are moved on by the page instead.
const inTurn = () => Boolean(player.clip && player.queue?.length > 1);
function tellStretch() {
  if (inTurn()) audio.setStretch?.(null, null);
  else audio.setStretch?.(player.loopFrom, player.loopTo);
}

function drawPlayer() {
  const e = player.entry;
  if (!e) return;
  tellStretch();
  $('now-art').replaceChildren(art(e.feed, e.feedTitle));
  $('now-title').textContent = e.title;
  $('now-feed').textContent = `${e.feedTitle} · ${e.shelfName}`;
  const playing = !audio.paused;
  $('play').replaceChildren(icon(playing ? 'pause' : 'play'));
  $('play').setAttribute('aria-label', playing ? 'Pause' : 'Play');
  $('skip-back').querySelector('.n').textContent = e.settings['skip-back'];
  $('skip-forward').querySelector('.n').textContent = e.settings['skip-forward'];
  $('skip-back').title = `Back ${e.settings['skip-back']} seconds`;
  $('skip-forward').title = `Forward ${e.settings['skip-forward']} seconds`;
  const speed = $('speed');
  const choices = [...new Set([...SPEEDS, e.settings.speed])].sort((a, b) => a - b);
  speed.replaceChildren(...choices.map((s) => h('option', { value: s, selected: s === e.settings.speed }, `${s}×`)));
  speed.title = `The speed for everything on ${e.shelfName}`;
  const looping = player.loopTo != null;
  const marking = player.loopFrom != null && !looping;
  $('loop-from').hidden = looping || marking || Boolean(e.clip);
  $('loop-to').hidden = !marking || Boolean(e.clip);
  $('loop-clear').hidden = (!looping && !marking) || Boolean(e.clip);
  const lined = state.line.entries.filter((x) => x.key !== e.key).length;
  $('line-open').hidden = Boolean(e.clip) || (!lined && !document.body.dataset.full);
  $('line-open').lastChild.textContent = lined ? `Up next · ${lined}` : 'Up next';
  $('clip-keep').hidden = !looping || Boolean(e.clip);
  $('clip-quick').hidden = looping || marking || Boolean(e.clip);
  // One control in three states: off, the start marked, repeating.
  $('loop-to').replaceChildren(icon('loop'), marking ? `A ${clock(player.loopFrom)} → B` : '');
  $('loop-clear').replaceChildren(...(looping ? [icon('loop'), `${clock(player.loopFrom)}–${clock(player.loopTo)}`] : [icon('cross'), 'Cancel']));
  if (looping) $('loop-clear').setAttribute('aria-label', `Repeating ${clock(player.loopFrom)} to ${clock(player.loopTo)} · stop`);
  else $('loop-clear').removeAttribute('aria-label');
  $('loop-clear').classList.toggle('on', looping);
  $('mark-a').hidden = !(looping || marking) || Boolean(e.clip);
  $('mark-b').hidden = !looping || Boolean(e.clip);
  $('player').dataset.hue = e.clip ? SCRAP_HUE : hueOf(e.shelf);
  const full = document.body.dataset.full;
  $('expand').setAttribute('aria-label', full ? 'Playing' : 'Open the player');
  $('expand').tabIndex = full ? -1 : 0;
  $('full-from').textContent = `Playing from ${e.shelfName}`;
  $('slower').disabled = speed.selectedIndex <= 0;
  $('faster').disabled = speed.selectedIndex >= speed.options.length - 1;
  drawNotes();
  drawSleep();
  drawTime();
}

function drawTime() {
  const total = audio.duration || player.entry?.seconds || 0;
  $('time-at').textContent = clock(audio.currentTime);
  $('time-left').textContent = total ? `−${clock(total - audio.currentTime)}` : '';
  if (!$('bar').matches(':active')) $('bar').value = total ? Math.round((audio.currentTime / total) * 1000) : 0;
  $('bar').style.setProperty('--at', `${$('bar').value / 10}%`);
  // The stretch being repeated, or being marked out.
  const share = (seconds) => `${total ? Math.min(100, (seconds / total) * 100) : 0}%`;
  // What has been kept from this, each a band on the line.
  const bands = `${player.entry?.key}:${total}:${player.entry?.clips?.length ?? 0}`;
  if (player.bands !== bands) {
    player.bands = bands;
    const kept = (player.entry?.clips ?? []).filter((c) => c.sound && total);
    const band = 'hsl(48 90% 60% / .55)';
    $('bar').style.setProperty('--clips', kept.length
      ? kept.map((c) => `linear-gradient(to right, transparent ${share(c.from)}, ${band} ${share(c.from)}, ${band} ${share(c.to)}, transparent ${share(c.to)})`).join(', ')
      : 'none');
  }
  $('bar').style.setProperty('--from', player.loopFrom == null ? '0%' : share(player.loopFrom));
  $('bar').style.setProperty('--to', player.loopFrom == null ? '0%' : share(player.loopTo ?? Math.max(player.loopFrom, audio.currentTime)));
  $('mark-a').style.insetInlineStart = share(player.loopFrom ?? 0);
  $('mark-b').style.insetInlineStart = share(player.loopTo ?? 0);
}

async function savePosition() {
  const e = player.entry;
  if (!e || e.clip || !isFinite(audio.currentTime) || audio.readyState === 0) return;
  // A phone's player is asked where it is, not guessed at: the page may
  // not have been run for hours. If it does not answer, only a place
  // the page was told (it is paused) is worth recording.
  if (audio.sync && !(await audio.sync()) && !audio.paused) return;
  if (player.entry !== e) return;
  player.savedAt = Date.now();
  try {
    await call('position', { key: e.key, seconds: Math.round(audio.currentTime * 10) / 10 });
  } catch (err) { /* said next time something else fails */ }
}

audio.addEventListener('loadedmetadata', () => {
  if (player.wantStart > 0 && player.wantStart < (audio.duration || Infinity) - 1) audio.currentTime = player.wantStart;
  player.wantStart = 0;
  // Setting the address resets the speed.
  if (player.entry) audio.playbackRate = player.entry.settings.speed;
});
audio.addEventListener('play', () => { drawPlayer(); drawList(); if (state.open) drawEntry(); });
audio.addEventListener('pause', async () => {
  drawPlayer();
  if (audio.ended) return;
  await savePosition();
  await refreshAfterChange(player.entry?.key);
});
audio.addEventListener('timeupdate', () => {
  drawTime();
  // Where playback has got to is recorded now and then, not continuously.
  if (!audio.paused && Date.now() - player.savedAt > 60000) savePosition();
});
audio.addEventListener('playing', tellStretch);
audio.addEventListener('moved', (ev) => movedOn(ev.detail.from, ev.detail.to));
audio.addEventListener('elsewhere', () => takeUpPlaying());
// The phone's player has played the same one again: it was heard once more.
audio.addEventListener('again', async () => {
  const e = player.entry;
  if (!e || e.clip) return;
  await call('done', { key: e.key }).catch(() => {});
  audio.forgetLeft?.();
  // Where the sleep counts episodes, that was one of them.
  if (player.sleep?.end > 1) {
    oneHeard();
    tellAfter();
  }
  await refreshAfterChange(e.key);
});
audio.addEventListener('playing', () => note(`playing ${audio.currentSrc} at ${audio.currentTime.toFixed(1)}s, speed ${audio.playbackRate}`));
audio.addEventListener('error', () => {
  note(`could not play ${audio.currentSrc}: ${audio.error?.code} ${audio.error?.message ?? ''}`);
  if (player.entry && audio.src) notice('That could not be played. The address may have moved, or you may be offline.');
});
audio.addEventListener('ended', async () => {
  const e = player.entry;
  if (!e) return;
  if (e.clip) return clipOver();
  try {
    await call('position', { key: e.key, seconds: audio.duration || 0 });
    await call('done', { key: e.key });
  } catch (err) {
    trouble(err);
  }
  // Set to stop at the end of this one: it does, whatever the shelf plays
  // next. Set to stop after more, it stops here too if nothing follows.
  const counting = player.sleep?.end;
  state.line = await call('line').catch(() => state.line);
  const follows = await whatFollows(e);
  if (counting && !follows) sleepNow();
  else oneHeard();
  if (follows?.again) {
    audio.currentTime = 0;
    audio.play().catch(() => {});
  } else if (follows?.key) {
    await play(follows.key);
  }
  await refreshAfterChange(e.key);
  drawPlayer();
});

// Repeating a stretch needs a finer watch than the player's own updates.
setInterval(() => {
  if (player.loopTo == null || audio.paused || audio.currentTime < player.loopTo) return;
  if (audio.setStretch && !inTurn()) return; // the phone's player sees to it
  if (inTurn()) {
    player.loopTo = null; // so that this is asked once
    clipOver();
  } else {
    audio.currentTime = player.loopFrom;
  }
}, 30);

$('play').onclick = toggle;
$('skip-back').onclick = () => skip(-(player.entry?.settings['skip-back'] ?? 10));
$('skip-forward').onclick = () => skip(player.entry?.settings['skip-forward'] ?? 30);
$('bar').oninput = () => {
  const total = audio.duration || 0;
  if (total) audio.currentTime = ($('bar').value / 1000) * total;
};
$('speed').onchange = async () => {
  const e = player.entry;
  const value = $('speed').value;
  audio.playbackRate = Number(value);
  if (e.clip) {
    // The scrapbook's own speed, for this sitting.
    player.clipSpeed = e.settings.speed = Number(value);
    return drawPlayer();
  }
  try {
    await call('shelf_set', { shelf: e.shelf, setting: 'speed', value });
    e.settings.speed = Number(value);
    drawPlayer();
    await loadOverview();
  } catch (err) {
    trouble(err);
  }
};
$('loop-from').onclick = () => { player.loopFrom = audio.currentTime; drawPlayer(); };
$('loop-to').onclick = () => {
  if (audio.currentTime - player.loopFrom < 0.5) return notice('Let it play a little further first.');
  player.loopTo = audio.currentTime;
  audio.currentTime = player.loopFrom;
  drawPlayer();
};
$('loop-clear').onclick = () => { player.loopFrom = player.loopTo = null; drawPlayer(); };
$('line-open').prepend(icon('line'));
$('line-open').onclick = openLine;
$('clip-quick').prepend(icon('clip'));
$('clip-keep').prepend(icon('clip'));
$('clip-quick').onclick = keepLast;
$('clip-keep').onclick = keepStretch;
$('expand').onclick = openFull;
$('expand').onkeydown = (ev) => { if (ev.key === 'Enter') openFull(); };
$('full-close').onclick = closeFull;
$('slower').onclick = () => stepSpeed(-1);
$('faster').onclick = () => stepSpeed(1);
document.addEventListener('keydown', (ev) => { if (ev.key === 'Escape' && document.body.dataset.full && !document.querySelector('dialog[open]')) closeFull(); });

window.addEventListener('pagehide', () => { savePosition(); });
document.addEventListener('visibilitychange', () => {
  if (document.hidden) savePosition();
  // Back on the screen: what the phone's player did meanwhile is asked for at once.
  else audio.sync?.();
});

// ---- Keys --------------------------------------------------------------

document.addEventListener('keydown', (ev) => {
  if (ev.target.closest('input, select, textarea, dialog') || ev.ctrlKey || ev.metaKey || ev.altKey) return;
  const lines = state.list?.entries ?? [];
  const at = lines.findIndex((x) => x.key === state.open?.key);
  if (ev.key === ' ' && player.entry) { ev.preventDefault(); toggle(); }
  else if (ev.key === 'ArrowLeft' && player.entry) skip(-(player.entry.settings['skip-back']));
  else if (ev.key === 'ArrowRight' && player.entry) skip(player.entry.settings['skip-forward']);
  else if (ev.key === 'j' && lines[at + 1]) openEntry(lines[at + 1].key);
  else if (ev.key === 'k' && at > 0) openEntry(lines[at - 1].key);
  else if (ev.key === 'f' && state.open) setDone(state.open, !state.open.done);
});

// ---- Following, fetching, shelves --------------------------------------

// A page laid over what is there: the whole screen on a phone, the
// right-hand pane on the desktop. Never a box floating over the screen
// (SPEC.md §9.3). It is a step of its own, so the phone's way back
// closes it and nothing else.
function dialog(...children) {
  const d = $('dialog');
  d.replaceChildren(h('div', { class: 'sheet' },
    h('button', { class: 'away', type: 'button', onclick: closeDialog }, icon('chevron'), 'Back'),
    ...children.filter(Boolean)));
  if (!d.open) {
    d.show();
    if ('menu' in document.body.dataset) {
      // Asked for from the side menu: the menu goes, and the page takes
      // the menu's step, so one step back leaves where the menu was opened.
      drawSideMenu(false);
      over = false;
      history.replaceState({ deep, pane: document.body.dataset.pane, over, sheet: true }, '');
    } else {
      history.pushState({ deep, pane: document.body.dataset.pane, over, sheet: true }, '');
    }
  }
  d.scrollTop = 0;
  // A page that asks for words starts in the box for them; one of settings starts nowhere.
  d.querySelector('form input[type=text]')?.focus({ preventScroll: true });
  return d;
}
const closeDialog = () => {
  const d = $('dialog');
  if (!d.open) return;
  d.close();
  if (history.state?.sheet) history.back();
};
document.addEventListener('keydown', (ev) => { if (ev.key === 'Escape' && $('dialog').open) closeDialog(); });
$('more').append(icon('more'));
const moreMenu = (open) => {
  $('more-menu').hidden = !open;
  $('more').setAttribute('aria-expanded', String(open));
};
$('more').onclick = (ev) => { ev.stopPropagation(); moreMenu($('more-menu').hidden); };
document.addEventListener('click', () => moreMenu(false));
document.addEventListener('keydown', (ev) => { if (ev.key === 'Escape') moreMenu(false); });

// This device's own settings: how often to look, and room for downloads.
const EVERY = { 15: 'every 15 minutes', 30: 'every half hour', 60: 'every hour', 180: 'every 3 hours', 720: 'twice a day', 1440: 'once a day', 0: 'only when I press Fetch new' };
$('device').onclick = async () => {
  let device;
  try {
    device = await call('device');
  } catch (err) {
    return trouble(err);
  }
  const problem = h('p', { class: 'problem', role: 'alert' });
  const set = async (setting, value) => {
    problem.textContent = '';
    try {
      await call('device_set', { setting, value: String(value) });
      if (setting === 'fetch-every') window.FoolscapDevice?.background?.(Number(value));
    } catch (err) {
      problem.textContent = `${String(err).replace(/^./, (c) => c.toUpperCase())}.`;
    }
  };
  const every = device.settings['fetch-every'];
  const choices = { ...EVERY };
  if (!(every in choices)) choices[every] = `every ${every} minutes`;
  const held = device.downloads;
  dialog(
    h('h3', {}, 'Fetching and downloads'),
    h('p', { class: 'note' }, 'These are for this device only. What each shelf downloads, and when it lets go, is in that shelf\'s settings.'),
    h('label', {}, 'Look for new things', h('select', { onchange: (e) => set('fetch-every', e.target.value) },
      ...Object.entries(choices).sort((a, b) => (Number(a[0]) || 1e9) - (Number(b[0]) || 1e9)).map(([value, words]) => h('option', { value, selected: Number(value) === every }, words)))),
    h('label', {}, 'Room for downloads, GB', h('input', { type: 'number', min: 0, max: 4000, step: 0.5, value: device.settings['download-space'] / 1000, onchange: (e) => set('download-space', Number(e.target.value) * 1000) })),
    // Only where the device says what its connection is: a phone.
    device.metered === null ? null : h('label', {}, 'Downloads on mobile data', h('select', { onchange: (e) => set('mobile-downloads', e.target.value) },
      h('option', { value: 0, selected: !device.settings['mobile-downloads'] }, 'wait for wi-fi'),
      h('option', { value: 1, selected: Boolean(device.settings['mobile-downloads']) }, 'download anyway'))),
    device.metered === null ? null : h('p', { class: 'note', id: 'mobile' }, device.metered && !device.settings['mobile-downloads']
      ? 'This is mobile data now, so what the shelves download is waiting for wi-fi. Looking for new things goes on, and so does a download you ask for by hand.'
      : 'With the app closed, the phone still looks for new things and downloads what the shelves ask for.'),
    h('p', { class: 'note', id: 'held' }, held.count ? `${held.count === 1 ? 'One download' : `${held.count} downloads`} on this device, taking ${megabytes(held.bytes)}.` : 'Nothing is downloaded yet.'),
    h('p', { class: 'note' }, 'When the room runs out, downloads a shelf no longer asks for go first, oldest first. What you asked for by hand, and what you have not heard, is never removed to make room.'),
    problem,
    h('div', { class: 'buttons' }, h('button', { class: 'primary', onclick: closeDialog }, 'Done')),
  );
};

// About the app: what it is, where its code is kept, and a way to say
// thank you. The links leave the app, as any link does.
const CODE = 'https://github.com/tinpotnick/foolscap';
const COFFEE = 'https://buymeacoffee.com/tinpotnick';
$('about-app').onclick = async () => {
  const { version } = await call('about').catch(() => ({ version: null }));
  const way = (id, mark, name, says, address) => h('button', { class: 'thing way-out', id, type: 'button', onclick: () => openLink(address) },
    h('span', { class: 'mark', 'aria-hidden': 'true' }, icon(mark)),
    h('span', { class: 'named' }, h('b', {}, name), h('span', { class: 'says' }, says)),
    icon('out'));
  dialog(
    h('h3', {}, 'About Foolscap'),
    h('p', { class: 'about-says' }, 'A podcast player and feed reader that is yours. No account, no server, and nobody in the middle deciding what you see.'),
    h('p', { class: 'note', id: 'about-version' }, [version ? `Version ${version}.` : null, 'Free to use, change and share, under the MIT licence.'].filter(Boolean).join(' ')),
    way('about-code', 'list', 'The code, on GitHub', 'Read it, report a fault, or help', CODE),
    way('about-coffee', 'heart', 'Buy me a coffee', 'If Foolscap is useful to you', COFFEE),
    h('p', { class: 'note' }, 'Each opens in your browser.'),
    h('div', { class: 'buttons' }, h('button', { class: 'primary', onclick: closeDialog }, 'Done')),
  );
};

// ---- Discover: finding things to follow (SPEC.md §6) --------------------
// A place of its own, beside the scrapbook. Three ways in of equal
// weight on the left: a name, an address, lists. What one of them opens
// is on the right. Nothing here is a dialog.

const sentence = (err) => `${String(err?.message ?? err).replace(/^./, (c) => c.toUpperCase())}.`;
const looksLikeAddress = (words) => /^\S+$/.test(words) && /^https?:|\.|^localhost\b/i.test(words);
const hostOf = (address) => { try { return new URL(address).host.replace(/^www\./, ''); } catch { return address; } };
// The shelf chosen on Discover's front is the one offered wherever
// something can be followed from, and choosing there changes it here.
const shelfChoice = (chosen) => h('select', { onchange: (e) => ways?.choose?.(e.target.value) },
  ...state.overview.shelves.map((s) => h('option', { value: s.id, selected: s.id === chosen }, s.name)));
const ontoShelf = () => ways?.shelf?.() ?? state.was?.shelf ?? 'news';
const NOTHING_OPEN = 'Choose something to read or hear.';
// Who can be asked for a name (SPEC.md §6.3). Neither wants a key.
const CATALOGUES = {
  apple: { name: 'Apple', setting: 'ask-apple', short: 'The largest catalogue of podcasts', says: 'Apple keeps the largest catalogue of podcasts.' },
  fyyd: { name: 'fyyd', setting: 'ask-fyyd', short: 'An independent directory, kept in Germany', says: 'fyyd is an independent podcast directory, kept in Germany. It is asked the same way: the words you typed and nothing else.' },
};

// Pictures of things not followed yet: asked for only when a row comes
// on screen, a few at a time, and kept by the shell from then on.
const pictures = new Map(); // feed id -> a picture, or null if there is none
const wanting = [];
let fetchingArt = 0;
function nextArt() {
  while (fetchingArt < 4 && wanting.length) {
    const { n, el } = wanting.shift();
    if (!el.isConnected) continue;
    fetchingArt += 1;
    call('art', { address: n.address, picture: n.picture ?? null, site: n.site ?? null })
      .then((picture) => {
        pictures.set(n.feed, picture);
        if (picture) showArt(el, picture);
      })
      .catch(() => {})
      .finally(() => { fetchingArt -= 1; nextArt(); });
  }
}
function showArt(el, picture) {
  el.classList.add('has');
  el.replaceChildren(h('img', { src: picture, alt: '' }));
}
const seen = new IntersectionObserver((rows) => {
  for (const r of rows) {
    if (!r.isIntersecting) continue;
    seen.unobserve(r.target);
    wanting.push({ n: r.target.named, el: r.target });
  }
  nextArt();
}, { rootMargin: '200px' });
/// The picture of something a list or a catalogue names.
function namedArt(n) {
  const el = art(n.feed, n.title);
  if (covers.has(n.feed)) return el;
  if (pictures.get(n.feed)) showArt(el, pictures.get(n.feed));
  else if (!pictures.has(n.feed)) {
    el.named = n;
    seen.observe(el);
  }
  return el;
}

/// A feed that a list names, or that was found by name, with a way to
/// follow it on the shelf chosen above.
function namedRow(n, shelf, under) {
  const row = h('li', { class: n.gone ? 'gone' : '', 'data-address': n.address });
  const act = h('span', { class: 'act' });
  const followed = (name) => act.replaceChildren(h('span', { class: 'on' }, icon('check'), name ? `On ${name}` : 'Followed'));
  const offer = () => {
    const go = h('button', {
      class: n.gone ? '' : 'primary',
      type: 'button',
      'aria-label': `Follow ${n.title}`,
      onclick: async () => {
        go.disabled = true;
        go.textContent = 'Looking…';
        try {
          const got = await call('follow', { address: n.address, shelf: shelf.value });
          followed(state.overview.shelves.find((x) => x.id === got.shelf)?.name);
          refreshAfterChange().catch(() => {});
        } catch (err) {
          act.replaceChildren(h('span', { class: 'problem', role: 'alert' }, sentence(err)));
        }
      },
    }, 'Follow');
    act.replaceChildren(go);
  };
  if (n.followed != null) followed(n.followed);
  else offer();
  const about = n.gone ? 'Dropped from the list' : [n.new && !under ? 'Added' : null, under, n.about].filter(Boolean).join(' · ');
  row.append(
    namedArt(n),
    // Its name is the way to more about it, before following.
    h('button', { class: 'thing', type: 'button', title: 'More about it', onclick: () => openFound({ peek: { title: n.title, address: n.address, picture: n.picture ?? null, site: n.site ?? null, feed: n.feed } }, true) },
      h('span', { class: 'name', dir: 'auto' }, n.title),
      about ? h('span', { class: `says${n.new ? ' new' : ''}`, dir: 'auto' }, about) : null),
    act);
  return row;
}

/// A list, as a row to press.
function listRow(title, about, right, open) {
  return h('li', {},
    h('button', { class: 'thing list', type: 'button', onclick: open },
      h('span', { class: 'mark', 'aria-hidden': 'true' }, icon('list')),
      h('span', { class: 'named' },
        h('span', { class: 'name', dir: 'auto' }, title),
        about ? h('span', { class: 'says', dir: 'auto' }, about) : null),
      right ? h('span', { class: 'count' }, right) : null));
}

// The left: the ways in. Built once each time Discover is opened, so
// that what is being typed is not lost when something else is redrawn;
// only the lists are looked at again.
let ways = null;
function drawDiscover() {
  $('list-heading').textContent = 'Discover';
  $('list-sub').textContent = 'Find something to follow';
  $('list-tools').replaceChildren();
  $('about-art').replaceChildren();
  $('list-note').textContent = '';
  $('about').hidden = true;
  document.querySelector('#list > .toggle')?.remove();
  $('list-tools').replaceChildren(h('span', { class: 'stamp', 'aria-hidden': 'true' }, 'Foolscap'));
  if (!ways) {
    // One box takes a name, the address of a site or a feed, or the
    // address of a list, and its button says which it will be.
    const box = h('input', { type: 'text', 'aria-label': 'A name or an address', placeholder: 'bbc.co.uk, or "In Our Time"', required: true, autocapitalize: 'off', spellcheck: false });
    const mark = h('span', { class: 'kind', 'aria-hidden': 'true' }, icon('search'));
    const go = h('button', { class: 'primary', type: 'submit' }, 'Go');
    const kindOf = (words) => (/\.opml([?#]|$)/i.test(words) ? 'list' : looksLikeAddress(words) ? 'address' : 'name');
    box.oninput = () => {
      const kind = kindOf(box.value.trim());
      go.textContent = { list: 'Open', address: 'Follow', name: 'Go' }[kind];
      mark.replaceChildren(icon({ list: 'list', address: 'plus', name: 'search' }[kind]));
    };
    const paste = navigator.clipboard?.readText ? h('button', {
      class: 'round', type: 'button', 'aria-label': 'Paste an address', title: 'Paste',
      onclick: async () => {
        try {
          box.value = (await navigator.clipboard.readText()).trim();
          box.oninput();
          box.focus();
        } catch {
          notice('The clipboard could not be read. Paste into the box instead.');
        }
      },
    }, icon('paste')) : null;
    // The shelf a new thing goes on: one press.
    let chosen = state.overview.shelves.some((x) => x.id === state.was?.shelf) ? state.was.shelf : 'news';
    const pills = h('div', { class: 'pills', role: 'radiogroup', 'aria-label': 'Put it on' });
    const drawPills = () => pills.replaceChildren(...state.overview.shelves.map((x) => h('button', {
      type: 'button', role: 'radio', 'aria-checked': String(x.id === chosen), 'data-hue': hueOf(x.id),
      onclick: () => { chosen = x.id; drawPills(); },
    }, h('span', { dir: 'auto' }, x.name))));
    drawPills();
    const problem = h('p', { class: 'problem', role: 'alert' });
    const submit = async (ev) => {
      ev.preventDefault();
      const words = box.value.trim();
      const kind = kindOf(words);
      problem.textContent = '';
      if (kind === 'name') return openFound({ name: words });
      if (kind === 'list') return openFound({ list: words, trail: [] });
      go.disabled = true;
      problem.textContent = 'Looking…';
      try {
        const got = await call('follow', { address: words, shelf: chosen });
        notice(`Following ${got.title}.`);
        await loadOverview();
        await show({ feed: got.feed });
      } catch (err) {
        go.disabled = false;
        // It may be a list at an address that does not say so.
        const address = /^https?:/i.test(words) ? words : `https://${words}`;
        const list = await call('list_open', { address }).catch(() => null);
        if (list?.names.length) {
          problem.textContent = '';
          return openFound({ list: address, trail: [] });
        }
        problem.textContent = sentence(err);
      }
    };
    const tiles = h('div', { class: 'tiles' });
    const index = h('div', {});
    ways = { tiles, index, shelf: () => chosen, choose: (id) => { chosen = id; drawPills(); } };
    $('discover').replaceChildren(h('div', { class: 'finding' },
      h('section', { class: 'way' },
        h('form', { onsubmit: submit },
          // The shelf first, so that the button to go is the last thing in the form.
          h('div', { class: 'onto' }, h('span', {}, 'Put it on'), pills),
          h('label', { for: 'omnibox' }, 'A name, or the address of a site, a feed or a list'),
          h('div', { class: 'omnibox' }, mark, Object.assign(box, { id: 'omnibox' }), paste, go)),
        problem,
        h('p', { class: 'private' }, icon('lock'), 'Your lists are looked in first. Nobody else is asked unless you say so.')),
      h('section', { class: 'browse' },
        h('h3', {}, 'Browse lists'),
        h('p', {}, 'A list is someone\'s own choice of feeds, kept at an address. Nothing on one is followed until you pick it.'),
        index,
        tiles)));
  }
  return drawLists();
}

/// The lists that are yours, and the open index until it is one of them.
async function drawLists() {
  if (!ways) return;
  let known;
  try {
    known = await call('lists');
  } catch (err) {
    note(`could not read the lists: ${err}`);
    return;
  }
  ways.index.replaceChildren();
  ways.address = known.index?.address ?? null;
  const card = (title, says, open) => h('button', { class: 'tile index', type: 'button', onclick: open },
    h('span', { class: 'mark', 'aria-hidden': 'true' }, icon('page')),
    h('span', { class: 'named' }, h('span', { class: 'name', dir: 'auto' }, title), h('span', { class: 'says', dir: 'auto' }, says)),
    icon('chevron'));
  if (known.index && !known.index.followed) {
    ways.index.append(card('The open index', 'Lists to start from, by subject, kept in the open', () => openFound({ list: known.index.address, trail: [] })));
  }
  ways.tiles.replaceChildren(
    ...known.lists.map((l) => h('button', { class: 'tile', type: 'button', title: l.keeper ? `Kept by ${l.keeper}` : hostOf(l.address), onclick: () => openFound({ list: l.address, trail: [] }) },
      h('span', { class: `count${l.new ? ' new' : ''}` }, l.new ? `${l.new} new` : l.problem && l.problem !== 'carried' ? 'out of reach' : l.count === 1 ? 'names 1' : `names ${l.count}`),
      h('span', { class: 'name', dir: 'auto' }, l.title),
      h('span', { class: 'says', dir: 'auto' }, l.keeper ? `kept by ${l.keeper}` : hostOf(l.address)))),
    // Feeds brought in from another app, as a file.
    h('button', { class: 'tile file', type: 'button', onclick: () => $('import-file').click() },
      h('span', { class: 'count' }, 'From a file'), h('span', { class: 'name' }, 'Bring in feeds')));
}

// The right: what was opened. Each is a step in the window's history,
// so the phone's way back goes up one list at a time.
// A page stepped on from is kept as it was drawn, with its place, so
// that stepping back shows it as it was left: what a catalogue answered
// is not asked for again, and nothing has to be looked for twice.
const keptPages = new Map();
const pageKey = (what) => JSON.stringify(what ?? null);
// What was followed from a page further on, to say so on the way back.
const followedSince = new Map();
function openFound(what, nested = false) {
  const now = $('entry-body').querySelector(':scope > .found');
  if (nested && now && history.state?.found) keptPages.set(pageKey(history.state.found), { node: now, place: $('entry').scrollTop, turn: drawing });
  else if (!nested) {
    keptPages.clear();
    followedSince.clear();
  }
  if (document.body.dataset.pane === 'entry' && deep >= DEPTH.entry) {
    if (nested) {
      deep += 1;
      history.pushState({ deep, pane: 'entry', found: what }, '');
    } else {
      history.replaceState({ deep, pane: 'entry', found: what }, '');
    }
  } else {
    pane('entry');
    history.replaceState({ deep, pane: 'entry', found: what }, '');
  }
  drawFound(what);
}

let drawing = 0; // so that a slow answer does not draw over a later page
let turns = 0; // never given out twice, though a page kept may be shown again
function drawFound(what) {
  state.open = null;
  state.clip = null;
  const kept = keptPages.get(pageKey(what));
  if (kept && state.view.discover) {
    keptPages.delete(pageKey(what));
    // Its own turn again, so that what it does next can still draw.
    drawing = kept.turn;
    for (const row of kept.node.querySelectorAll('li[data-address]')) {
      if (!followedSince.has(row.dataset.address)) continue;
      const name = followedSince.get(row.dataset.address);
      row.querySelector('.act')?.replaceChildren(h('span', { class: 'on' }, icon('check'), name ? `On ${name}` : 'Followed'));
    }
    $('entry-body').replaceChildren(kept.node);
    $('entry').scrollTop = kept.place;
    return undefined;
  }
  turns += 1;
  const turn = drawing = turns;
  const page = (...children) => {
    if (turn !== drawing || !state.view.discover) return;
    $('entry-body').replaceChildren(h('div', { class: 'finding found' }, ...children.filter(Boolean)));
    $('entry').scrollTop = 0;
  };
  if (!what) return page(h('p', { class: 'note' }, 'Look for a name, give an address, or open a list.'));
  page(h('p', { class: 'note' }, 'Looking…'));
  return what.peek ? drawPeek(what.peek, page) : what.name ? drawName(what, page) : drawNamedList(what, page);
}

async function drawNamedList({ list: address, trail = [] }, page, again = false) {
  const up = trail.length ? h('button', { class: 'up', type: 'button', onclick: () => history.back() }, icon('chevron'), trail.at(-1).title) : null;
  let list;
  try {
    list = await call('list_open', { address, again });
  } catch (err) {
    return page(up,
      h('h2', {}, 'That list could not be opened'),
      h('p', { class: 'problem', role: 'alert' }, sentence(err)),
      h('p', { class: 'kept' }, `Foolscap asked ${hostOf(address)} for it. Check the address, or try again later.`));
  }
  const shelf = shelfChoice(ontoShelf());
  const feeds = list.names.filter((n) => !n.list);
  const rows = [];
  let heading = null;
  for (const n of list.names) {
    const under = n.gone ? 'No longer on the list' : n.under;
    if (under !== heading) {
      heading = under;
      if (under) rows.push(h('li', { class: 'under' }, under));
    }
    rows.push(n.list
      ? listRow(n.title, n.about ?? hostOf(n.address), null, () => openFound({ list: n.address, trail: [...trail, { address, title: list.title }] }, true))
      : namedRow(n, shelf));
  }
  const kept = [
    list.keeper ? `A list kept by ${list.keeper}, at ${hostOf(list.address)}.` : `A list kept at ${hostOf(list.address)}.`,
    list.problem === 'carried' ? 'It could not be reached, so this is the copy that came with the app.'
      : list.problem ? `It could not be reached just now (${list.problem}), so this is how it was on ${day(list.fetched)}.` : null,
    feeds.length ? 'Nothing is followed from it unless you say so.' : null,
    list.more ? `It names ${list.more} more than Foolscap keeps from one list.` : null,
  ].filter(Boolean).join(' ');
  const redraw = (once) => drawNamedList({ list: address, trail }, page, once);
  const follow = h('button', {
    type: 'button',
    onclick: async () => {
      try {
        if (list.followed) await call('list_unfollow', { id: list.id });
        else await call('list_follow', { address: list.address });
        notice(list.followed ? `No longer following the list ${list.title}. What you followed from it stays.` : `Following the list ${list.title}. You will be shown what its keeper adds.`);
        await redraw(false);
        drawLists();
      } catch (err) {
        trouble(err);
      }
    },
  }, list.followed ? 'Stop following this list' : 'Follow this list');
  page(up,
    h('h2', { dir: 'auto' }, list.title),
    h('p', { class: 'kept' }, kept),
    h('div', { class: 'tools' },
      feeds.length ? h('label', {}, 'Put them on', shelf) : null,
      follow,
      h('button', { class: 'quiet', type: 'button', onclick: () => redraw(true) }, 'Look again')),
    list.names.length ? h('ol', {}, ...rows) : h('p', { class: 'kept' }, 'This list names nothing yet.'));
  // What was added has now been seen.
  if (list.followed && list.new) call('list_looked', { id: list.id }).then(drawLists).catch(() => {});
}

/// More about one thing before following it: what it says of itself,
/// and the latest in it. Fetching it tells its site, as following would.
async function drawPeek(n, page) {
  const up = h('button', { class: 'up', type: 'button', onclick: () => history.back() }, icon('chevron'), 'Back');
  page(up, h('div', { class: 'about-it' }, namedArt(n), h('div', {}, h('h2', { dir: 'auto' }, n.title))), h('p', { class: 'note' }, 'Looking…'));
  let it;
  try {
    it = await call('peek', { address: n.address });
  } catch (err) {
    return page(up, h('h2', { dir: 'auto' }, n.title), h('p', { class: 'problem', role: 'alert' }, sentence(err)),
      h('p', { class: 'kept' }, `Foolscap asked ${hostOf(n.address)} for it. It may be gone, or out of reach just now.`));
  }
  const shelf = shelfChoice(ontoShelf());
  const act = h('span', { class: 'act' });
  const on = (name) => act.replaceChildren(h('span', { class: 'on' }, icon('check'), name ? `On ${name}` : 'Followed'));
  if (it.followed != null) on(it.followed);
  else {
    const go = h('button', {
      class: 'primary',
      type: 'button',
      onclick: async () => {
        go.disabled = true;
        try {
          const got = await call('follow', { address: it.address, shelf: shelf.value });
          on(state.overview.shelves.find((x) => x.id === got.shelf)?.name);
          followedSince.set(n.address, state.overview.shelves.find((x) => x.id === got.shelf)?.name);
          refreshAfterChange().catch(() => {});
        } catch (err) {
          go.disabled = false;
          trouble(err);
        }
      },
    }, 'Follow');
    act.replaceChildren(h('label', {}, 'Put it on', shelf), go);
  }
  const words = it.about ? h('p', { class: 'kept says-all', dir: 'auto' }, it.about) : null;
  page(up,
    h('div', { class: 'about-it' }, namedArt({ ...n, feed: it.feed, picture: it.picture ?? n.picture }),
      h('div', {}, h('h2', { dir: 'auto' }, it.title), it.author ? h('p', { class: 'kept', dir: 'auto' }, it.author) : null)),
    words,
    h('div', { class: 'tools' }, act, it.site ? h('button', { type: 'button', onclick: () => openLink(it.site) }, icon('out'), 'Its site') : null),
    h('h4', {}, it.count ? `The latest of ${it.count} in its feed` : 'Its feed is empty'),
    it.latest.length ? h('ol', { class: 'latest' }, ...it.latest.map((e) => h('li', {},
      h('span', { class: 'thing' }, h('span', { class: 'name', dir: 'auto' }, e.title),
        h('span', { class: 'says' }, [e.published ? day(e.published) : null, e.seconds ? length(e.seconds) : null].filter(Boolean).join(' · '))))))
      : null,
    h('p', { class: 'kept small' }, `From ${hostOf(it.address)}. Nothing is kept from it unless you follow it.`));
}

async function drawName({ name: words }, page) {
  let got;
  try {
    got = await call('find', { words });
  } catch (err) {
    return page(h('h2', {}, 'That could not be looked for'), h('p', { class: 'problem', role: 'alert' }, sentence(err)));
  }
  const shelf = shelfChoice(ontoShelf());
  const yours = got.yours.map((f) => h('li', {}, art(f.feed, f.title),
    h('button', { class: 'thing', type: 'button', onclick: () => show({ feed: f.feed }) },
      h('span', { class: 'name', dir: 'auto' }, f.title), h('span', { class: 'says' }, `You follow it, on ${f.followed}`))));
  const here = [...yours, ...got.lists.map((n) => namedRow(n, shelf, `in ${n.from.title}`))];
  // Catalogues: each asked only when told to, once or from now on, and
  // each answer under the name of who gave it.
  const shown = new Set([...got.lists.map((n) => n.address)]);
  const sections = h('div', {});
  const offer = h('section', { class: 'asked offer' });
  const asked = new Set();
  const ask = async (who) => {
    const { name } = CATALOGUES[who];
    asked.add(who);
    drawOffer();
    const section = h('section', { class: 'asked' }, h('h4', {}, `From ${name}'s catalogue`), h('p', { class: 'kept' }, `Asking ${name}…`));
    sections.append(section);
    const stop = () => (got.asks[who] ? [h('button', { class: 'quiet', type: 'button', onclick: () => always(who, false) }, `Stop asking ${name} every time`)] : []);
    try {
      const answer = await call('ask', { who, words });
      const fresh = answer.results.filter((r) => !shown.has(r.address) && !got.yours.some((f) => f.feed === r.feed));
      for (const r of fresh) shown.add(r.address);
      section.replaceChildren(
        h('h4', {}, `From ${name}'s catalogue`),
        fresh.length ? h('ol', {}, ...fresh.map((r) => namedRow(r, shelf)))
          : h('p', { class: 'kept' }, answer.results.length ? `${name} named only what is shown above.` : `${name} has no podcast called "${words}". For a site, give its address instead.`),
        ...stop());
    } catch (err) {
      section.replaceChildren(h('h4', {}, `From ${name}'s catalogue`),
        h('p', { class: 'problem', role: 'alert' }, sentence(err)),
        h('button', { type: 'button', onclick: () => { section.remove(); ask(who); } }, 'Ask again'));
    }
  };
  const always = async (who, on) => {
    try {
      await call('device_set', { setting: CATALOGUES[who].setting, value: on ? '1' : '0' });
      got.asks[who] = on;
      if (on) ask(who);
      else {
        notice(`${CATALOGUES[who].name} will be asked only when you say.`);
        for (const b of sections.querySelectorAll('.quiet')) if (b.textContent.includes(CATALOGUES[who].name)) b.remove();
      }
    } catch (err) {
      trouble(err);
    }
  };
  function drawOffer() {
    const left = Object.keys(CATALOGUES).filter((who) => !asked.has(who));
    if (!left.length) return offer.replaceChildren();
    offer.replaceChildren(
      h('h4', {}, asked.size ? 'Ask another catalogue' : 'Ask a catalogue'),
      h('p', { class: 'kept' }, asked.size ? CATALOGUES[left[0]].says
        : 'Asking sends the one you choose the words you typed and nothing else. They have podcasts only: a site is found by its address.'),
      // One card for each: who it is, a button to ask now, and under a
      // rule the standing choice, set apart from the one press.
      ...left.map((who) => h('div', { class: 'source' },
        h('div', { class: 'who' },
          h('span', { class: 'mark', 'aria-hidden': 'true' }, icon('search')),
          h('span', { class: 'named' }, h('b', {}, CATALOGUES[who].name), h('span', { class: 'says' }, CATALOGUES[who].short)),
          h('button', { class: 'primary', type: 'button', 'aria-label': `Ask ${CATALOGUES[who].name} this once`, onclick: () => ask(who) }, 'Ask')),
        h('button', { class: 'every', type: 'button', 'aria-label': `Always ask ${CATALOGUES[who].name}`, 'aria-pressed': 'false', onclick: () => always(who, true) },
          h('span', {}, 'Ask every time I look for a name'), h('span', { class: 'switch', 'aria-hidden': 'true' })))));
  }
  page(
    h('h2', { dir: 'auto' }, `“${words}”`),
    here.length ? h('div', { class: 'tools' }, h('label', {}, 'Put them on', shelf)) : null,
    h('h4', {}, here.length ? 'In your lists · nobody was asked' : 'Not in your lists'),
    here.length ? h('ol', {}, ...here)
      : h('p', { class: 'kept' }, `Nothing called "${words}" is in the lists kept on this device.`),
    sections,
    offer);
  drawOffer();
  for (const who of Object.keys(CATALOGUES)) if (got.asks[who]) ask(who);
}

let fetching = false;
async function fetchAll(feeds, quiet = false) {
  if (fetching || !feeds.length) return;
  fetching = true;
  $('fetch').disabled = true;
  let found = 0;
  let failed = 0;
  let finished = 0;
  // A few at a time: quick, without leaning on any one site.
  const queue = [...feeds];
  const worker = async () => {
    for (let feed = queue.shift(); feed; feed = queue.shift()) {
      try {
        found += (await call('refresh', { feed: feed.id })).new;
      } catch (err) {
        failed += 1;
      }
      finished += 1;
      if (!quiet) notice(`Fetching… ${finished} of ${feeds.length}`, true);
    }
  };
  await Promise.all([worker(), worker(), worker(), worker()]);
  fetching = false;
  $('fetch').disabled = false;
  await refreshAfterChange();
  const failures = failed ? ` ${failed} could not be fetched; they are marked with a !` : '';
  if (!quiet || found) notice(`${found ? `${found} new.` : 'Nothing new.'}${failures}`);
}
$('fetch').onclick = () => fetchAll(allFeeds());

async function moveFeed(feed, shelf) {
  try {
    await call('move', { feed: feed.id, shelf });
    await refreshAfterChange();
  } catch (err) {
    trouble(err);
  }
}

function unfollow(feed) {
  dialog(
    h('h3', {}, `Stop following ${feed.title}?`),
    h('p', { class: 'note' }, 'What you have kept from it by hand stays. Everything else from it goes.'),
    h('div', { class: 'buttons' },
      h('button', { onclick: closeDialog }, 'Cancel'),
      h('button', {
        class: 'primary',
        onclick: async () => {
          closeDialog();
          try {
            await call('unfollow', { feed: feed.id });
            await loadOverview();
            await show({ shelf: feed.shelf });
          } catch (err) {
            trouble(err);
          }
        },
      }, 'Stop following')),
  );
}

$('add-shelf').onclick = () => {
  const name = h('input', { type: 'text', required: true });
  const problem = h('p', { class: 'problem', role: 'alert' });
  dialog(h('form', {
    onsubmit: async (ev) => {
      ev.preventDefault();
      try {
        const made = await call('shelf_add', { name: name.value });
        closeDialog();
        await loadOverview();
        await show({ shelf: made.id });
        shelfSettings(state.list.shelf);
      } catch (err) {
        problem.textContent = `${String(err).replace(/^./, (c) => c.toUpperCase())}.`;
      }
    },
  },
    h('h3', {}, 'A new shelf'),
    h('label', { class: 'wide' }, 'Its name', name),
    problem,
    h('div', { class: 'buttons' }, h('button', { type: 'button', onclick: closeDialog }, 'Cancel'), h('button', { class: 'primary', type: 'submit' }, 'Make it')),
  ));
  name.focus();
};

// How a shelf treats what is on it, in the words shown for each choice.
const SETTINGS = [
  ['finished', 'When finished', { goes: 'it goes away', 'stays-a-while': 'it stays for a while', stays: 'it stays' }],
  ['finished-days', '…for how many days', { min: 0, max: 365, step: 1 }],
  ['order', 'Order', { newest: 'newest first', oldest: 'oldest first' }],
  ['show', 'Show', { list: 'everything in one list', 'by-feed': 'each feed, with what is next' }],
  ['restart', 'Playing a finished one', { beginning: 'starts from the beginning', 'where-stopped': 'carries on where it stopped' }],
  ['repeat', 'When one ends', { off: 'stop', one: 'play it again', feed: 'play the next of its feed', shelf: 'play the next on the shelf' }],
  ['speed', 'Speed', { min: 0.25, max: 4, step: 0.05 }],
  ['skip-back', 'Skip back, seconds', { min: 1, max: 600, step: 1 }],
  ['skip-forward', 'Skip forward, seconds', { min: 1, max: 600, step: 1 }],
  ['download', 'Download', { next: 'the next few of each feed', everything: 'everything', 'when-asked': 'only when asked' }],
  ['download-count', '…how many', { min: 1, max: 100, step: 1 }],
  ['remove', 'Remove downloads', { 'after-finishing': 'after finishing', 'after-days': 'some days after finishing', never: 'never' }],
  ['remove-days', '…how many days', { min: 0, max: 365, step: 1 }],
  ['count-new', 'Count what is new', { true: 'yes, beside the shelf', false: 'no' }],
  ['pictures', 'Pictures in articles', { ask: 'ask each time', show: 'show them', 'leave-out': 'leave them out' }],
];

function shelfSettings(shelf) {
  const problem = h('p', { class: 'problem', role: 'alert' });
  const set = async (setting, value) => {
    problem.textContent = '';
    try {
      await call('shelf_set', { shelf: shelf.id, setting, value: String(value) });
      if (player.entry?.shelf === shelf.id) {
        player.entry.settings[setting] = typeof player.entry.settings[setting] === 'number' ? Number(value) : value;
        if (setting === 'speed') audio.playbackRate = Number(value);
        drawPlayer();
      }
      await refreshAfterChange(state.open?.key);
    } catch (err) {
      problem.textContent = `${String(err).replace(/^./, (c) => c.toUpperCase())}.`;
    }
  };
  const row = ([setting, label, choices]) => {
    const now = shelf.settings[setting];
    const control = 'min' in choices
      ? h('input', { type: 'number', ...choices, value: now, onchange: (e) => set(setting, e.target.value) })
      : h('select', { onchange: (e) => set(setting, e.target.value) },
        ...Object.entries(choices).map(([value, words]) => h('option', { value, selected: String(now) === value }, words)));
    return h('label', {}, label, control);
  };
  const group = (heading, names) => [h('h4', {}, heading), ...SETTINGS.filter(([setting]) => names.includes(setting)).map(row)];
  dialog(
    h('h3', {}, 'How this shelf treats things'),
    h('label', {}, 'Name', h('input', { type: 'text', value: shelf.name, onchange: (e) => set('name', e.target.value) })),
    ...group('What is on it', ['finished', 'finished-days', 'order', 'show', 'count-new']),
    ...group('Playing', ['restart', 'repeat', 'speed', 'skip-back', 'skip-forward']),
    ...group('Downloads', ['download', 'download-count', 'remove', 'remove-days']),
    ...group('Reading', ['pictures']),
    problem,
    h('div', { class: 'buttons' },
      h('button', {
        class: 'left',
        onclick: async () => {
          try {
            await call('shelf_remove', { shelf: shelf.id });
            closeDialog();
            await loadOverview();
            await show({ shelf: 'news' });
          } catch (err) {
            problem.textContent = `${String(err).replace(/^./, (c) => c.toUpperCase())}.`;
          }
        },
      }, 'Remove this shelf'),
      h('button', { type: 'button', onclick: () => shareShelf(shelf) }, 'Share as a list…'),
      h('button', { class: 'primary', onclick: closeDialog }, 'Done')),
  );
}

/// Save a shelf as a list for others to follow (SPEC.md §6.4).
function shareShelf(shelf) {
  const feeds = state.overview.shelves.find((s) => s.id === shelf.id)?.feeds.length ?? 0;
  const title = h('input', { type: 'text', value: shelf.name, required: true });
  const keeper = h('input', { type: 'text', placeholder: 'your name, if you like' });
  const problem = h('p', { class: 'problem', role: 'alert' });
  dialog(h('form', {
    class: 'finding',
    method: 'dialog',
    onsubmit: async (ev) => {
      ev.preventDefault();
      try {
        const { text, count } = await call('shelf_list', { shelf: shelf.id, title: title.value, keeper: keeper.value });
        const name = title.value.trim() || shelf.name;
        const where = await saveFile(`${name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '') || 'list'}.opml`, text, 'text/xml');
        if (!where) return;
        closeDialog();
        notice(`Saved a list of ${count === 1 ? 'one feed' : `${count} feeds`} as ${where}. Put it anywhere that gives it an address, and anyone can follow it.`);
      } catch (err) {
        problem.textContent = sentence(err);
      }
    },
  },
    h('h3', {}, `Share ${shelf.name} as a list`),
    h('p', { class: 'note' }, feeds
      ? `A list is one small file naming the ${feeds === 1 ? 'feed' : `${feeds} feeds`} on this shelf. Put it anywhere that gives it an address, such as a site of your own, and anyone can follow it. Nothing about what you have heard or kept goes in it.`
      : 'Nothing is followed on this shelf yet, so there is nothing to share.'),
    h('label', {}, 'Called', title),
    h('label', {}, 'Kept by', keeper),
    h('p', { class: 'note' }, 'Foolscap cannot hold the file for you: there is no Foolscap server. When the shelf changes, save it again to the same place.'),
    problem,
    h('div', { class: 'buttons' },
      h('button', { type: 'button', onclick: closeDialog }, 'Cancel'),
      h('button', { class: 'primary', type: 'submit', disabled: !feeds }, 'Save the list as a file'))));
}

// ---- In and out (SPEC.md §8.6) -----------------------------------------
// A backup is everything that is yours. A file of feeds (OPML) is what
// other apps read and write. Either can be brought in from the same
// place: the app tells them apart by what is in them.

// Put a file where the person can get at it. Says where it went, or
// nothing if they changed their mind.
async function saveFile(name, text, kind) {
  if (window.FoolscapDevice?.save) {
    return new Promise((done, failed) => {
      window.foolscapSaved = (saved, why) => (saved ? done('where you chose') : why ? failed(new Error(why)) : done(null));
      window.FoolscapDevice.save(name, kind, text);
    });
  }
  if (tauri) return tauri.core.invoke('save_file', { name, text });
  const link = h('a', { href: URL.createObjectURL(new Blob([text], { type: kind })), download: name });
  link.click();
  URL.revokeObjectURL(link.href);
  return `${name}, in your downloads`;
}

const today = () => {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
};

async function saveBackup() {
  try {
    const { text } = await call('backup');
    const where = await saveFile(`foolscap-backup-${today()}.json`, text, 'application/json');
    if (where) notice(`Backup saved: ${where}. Keep a copy somewhere other than this device.`, true);
  } catch (err) {
    trouble(err);
  }
}

async function saveFeeds() {
  try {
    const { text } = await call('export');
    const where = await saveFile('foolscap.opml', text, 'text/xml');
    if (where) notice(`What you follow was saved: ${where}.`, true);
  } catch (err) {
    trouble(err);
  }
}

$('import-file').onchange = async () => {
  const file = $('import-file').files[0];
  $('import-file').value = '';
  if (!file) return;
  try {
    if (file.size > 64 * 1024 * 1024) throw new Error('That file is too large to be a backup or a list of feeds');
    const took = await call('bring_in', { text: await file.text(), shelf: state.view.shelf ?? 'news' });
    closeDialog();
    await loadOverview();
    const more = took.added.length;
    if (took.backup) {
      notice(!took.changes ? 'Everything in that backup was here already.'
        : more ? `The backup was brought in. Now following ${more} more. Fetching ${more === 1 ? 'it' : 'them'}…`
        : 'The backup was brought in.', true);
    } else {
      notice(more ? `Now following ${more} more. Fetching ${more === 1 ? 'it' : 'them'}…` : 'Everything in that file was already followed.');
    }
    await fetchAll(allFeeds().filter((f) => took.added.includes(f.id)));
  } catch (err) {
    trouble(sentence(err));
  }
};

$('data').onclick = () => {
  const way = (id, mark, name, says, onclick) => h('button', { class: 'thing way-out', id, type: 'button', onclick },
    h('span', { class: 'mark', 'aria-hidden': 'true' }, icon(mark)),
    h('span', { class: 'named' }, h('b', {}, name), h('span', { class: 'says' }, says)));
  const shelf = state.overview?.shelves.find((s) => s.id === (state.view.shelf ?? 'news'))?.name ?? 'News';
  dialog(
    h('h3', {}, 'Backup, import and export'),
    h('p', { class: 'about-says' }, 'What is yours is kept on this device and nowhere else. A backup is how to keep it safe, and how to take it with you.'),
    h('h4', {}, 'A backup'),
    way('backup-save', 'save', 'Save a backup', 'What you follow, your shelves, what you have heard and read, your clips', saveBackup),
    way('backup-open', 'open', 'Bring a backup in…', 'On this device, or a new one', () => $('import-file').click()),
    h('p', { class: 'note' }, 'Bringing a backup in adds to what is here and takes nothing away, so it is safe to do twice. Downloads are not in a backup: they are fetched again.'),
    h('h4', {}, 'Other apps'),
    way('export', 'save', 'Save what I follow', 'As an OPML file, which most podcast apps and feed readers read', saveFeeds),
    way('import', 'open', 'Bring feeds in from another app…', `From its OPML file. They go on ${shelf}`, () => $('import-file').click()),
    h('div', { class: 'buttons' }, h('button', { class: 'primary', onclick: closeDialog }, 'Done')),
  );
};

// ---- Finding by name, in a feed or on a shelf (SPEC.md §4.2) -----------

function openFind() {
  $('find').hidden = false;
  $('find-open')?.setAttribute('aria-expanded', 'true');
  $('find-box').value = state.find ?? '';
  $('find-box').focus();
}

async function closeFind() {
  $('find').hidden = true;
  $('find-box').value = '';
  if (state.find) {
    state.find = '';
    await loadList();
  } else {
    $('find-open')?.setAttribute('aria-expanded', 'false');
  }
}

let findTimer = null;
$('find-box').oninput = () => {
  clearTimeout(findTimer);
  findTimer = setTimeout(async () => {
    const words = $('find-box').value.trim();
    if (words === (state.find ?? '')) return;
    state.find = words;
    await loadList();
  }, 180);
};
$('find').onsubmit = (ev) => { ev.preventDefault(); $('find-box').blur(); };
$('find-close').onclick = closeFind;
$('find-box').onkeydown = (ev) => { if (ev.key === 'Escape') { ev.stopPropagation(); closeFind(); } };

// ---- Your devices (SPEC.md §8) -----------------------------------------
// A computer shows a code; a phone reads it with its camera, or another
// computer has it pasted in. From then on they swap what each lacks
// whenever they meet on the same network.

const PAIRING = /^foolscap:\/\/pair\?/;

const lastMet = (at) => {
  if (!at) return 'not synced yet';
  const minutes = Math.max(0, Math.round((Date.now() / 1000 - at) / 60));
  if (minutes < 2) return 'synced just now';
  if (minutes < 90) return `synced ${minutes} minutes ago`;
  if (minutes < 36 * 60) return `synced ${Math.round(minutes / 60)} hours ago`;
  return `synced ${Math.round(minutes / 1440)} days ago`;
};

let devicesTimer = null;
const stopWatchingDevices = () => { clearInterval(devicesTimer); devicesTimer = null; };

async function openDevices() {
  stopWatchingDevices();
  let d;
  try { d = await call('devices'); } catch (err) { return trouble(err); }
  const way = (id, mark, name, says, onclick) => h('button', { class: 'thing way-out', id, type: 'button', onclick },
    h('span', { class: 'mark', 'aria-hidden': 'true' }, icon(mark)),
    h('span', { class: 'named' }, h('b', {}, name), h('span', { class: 'says' }, says)));
  const show = d.canShow && way('pair-show', 'swap', d.peers.length ? 'Add another device' : 'Show a code on this computer', 'Then scan it with Foolscap on your phone', showCode);
  // A phone reads the code with its camera, here in the app.
  const scan = window.FoolscapDevice?.scan && way('pair-scan', 'search', d.peers.length ? 'Scan another device’s code' : 'Scan the code', 'With this phone’s camera', scanCode);
  const read = way('pair-read', 'paste', 'I have a code from another device', 'Paste the line it shows', askForCode);
  const calls = d.peers.some((p) => p.called);
  dialog(
    h('h3', {}, 'Your devices'),
    h('p', { class: 'about-says' }, 'Sync a phone and a computer: what you follow, your shelves, what you have heard, your clips. They talk to each other over your own wi-fi, and to nobody else.'),
    d.peers.length > 0 && h('p', { class: 'note' }, 'It happens by itself: when Foolscap is opened, soon after anything changes, and every couple of minutes while it is open.'),
    d.peers.length > 0 && h('h4', {}, 'Syncing with'),
    d.paired && !d.peers.length && h('p', { class: 'note', id: 'no-peers' }, 'No other device has joined yet.'),
    d.peers.length > 0 && h('ul', { class: 'peers' }, ...d.peers.map((p) => h('li', { class: p.problem ? 'failing' : '' },
      h('div', { class: 'who' },
        h('b', { dir: 'auto' }, p.name),
        h('span', { class: 'says' }, p.problem ? `${lastMet(p.met)}. ${p.problem}.`
          : p.called ? lastMet(p.met) : `${lastMet(p.met)}. It syncs whenever Foolscap is open on it.`)),
      h('div', { class: 'acts' },
        // Only a device this one calls can be synced with from here.
        p.called && h('button', {
          class: 'sync-now',
          type: 'button',
          onclick: async (ev) => {
            ev.target.disabled = true;
            ev.target.textContent = 'Syncing…';
            try {
              if (!(await mayReachDevices())) {
                notice(NO_LEAVE, true);
              } else {
                // What stood in the way, if anything, is said on the device's
                // own row, which is redrawn below. A good sync says so
                // briefly, in place of any older complaint still showing.
                const went = await call('meet_now', { device: p.device }).then(() => true, () => false);
                if (went) {
                  notice(`Synced with ${p.name}.`);
                  await loadOverview();
                } else {
                  $('notice').hidden = true;
                }
              }
            } catch (err) {
              notice(sentence(err), true);
            }
            if ($('dialog').open) openDevices();
          },
        }, 'Sync now'),
        h('button', {
          class: 'quiet remove',
          type: 'button',
          'aria-label': `Remove ${p.name}`,
          onclick: async () => {
            await call('peer_remove', { device: p.device }).catch(trouble);
            notice(`${p.name} was removed. What is on each device stays on it.`, true);
            openDevices();
          },
        }, 'Remove'))))),
    !d.paired && !d.canShow && h('p', { class: 'note' }, 'Begin on a computer: under More, Your devices, it shows a code. Then scan it here.'),
    h('h4', {}, d.peers.length ? 'More devices' : 'Begin'),
    show, scan, read,
    h('div', { class: 'buttons' }, h('button', { class: 'primary', onclick: closeDialog }, 'Done')),
  );
}

// The code, for a camera to read or for copying to another computer.
async function showCode() {
  let code;
  try { code = await call('pair_show'); } catch (err) { return notice(sentence(err), true); }
  const before = (await call('devices')).peers.length;
  const size = code.rows.length;
  const squares = code.rows.flatMap((row, y) => [...row].map((dark, x) => (dark === '1' ? `M${x} ${y}h1v1h-1z` : ''))).join('');
  const picture = h('div', { class: 'pairing-code', id: 'pair-code', role: 'img', 'aria-label': 'A code for your other device to read' });
  picture.innerHTML = `<svg viewBox="-3 -3 ${size + 6} ${size + 6}" shape-rendering="crispEdges"><rect x="-3" y="-3" width="${size + 6}" height="${size + 6}" fill="#fff"/><path d="${squares}" fill="#000"/></svg>`;
  const line = h('input', { id: 'pair-link', class: 'command', type: 'text', readOnly: true, value: code.link, 'aria-label': 'The code as a line to copy', onfocus: (ev) => ev.target.select() });
  dialog(
    h('h3', {}, `Join ${code.name}`),
    h('p', { class: 'about-says' }, 'On your phone, open Foolscap, then More, Your devices, and scan this code. It asks before it joins.'),
    picture,
    h('p', { class: 'note' }, 'Keep this code to yourself: whoever reads it can see and change what you follow. Both devices need to be on the same wi-fi.'),
    h('h4', {}, 'For another computer'),
    h('p', { class: 'note' }, 'Copy this line, and paste it there under “I have a code from another device”.'),
    line,
    code.firewall && h('h4', {}, 'If this computer is not reached'),
    code.firewall && h('p', { class: 'note' }, 'Its firewall may be turning your phone away. This lets Foolscap through, typed in a terminal:'),
    code.firewall && h('pre', { class: 'command', id: 'firewall' }, code.firewall),
    h('div', { class: 'buttons' }, h('button', { class: 'primary', onclick: openDevices }, 'Done')),
  );
  // When a device joins, say so and go back to the list.
  devicesTimer = setInterval(async () => {
    if (!$('pair-code')?.isConnected || !$('dialog').open) return stopWatchingDevices();
    const now = await call('devices').catch(() => null);
    if (now && now.peers.length > before) {
      notice(`${now.peers[0].name} has joined.`, true);
      await loadOverview();
      openDevices();
    }
  }, 1500);
}

// The phone's camera, to read the code. What it reads is asked about
// before anything is joined, as a code from anywhere is.
function scanCode() {
  window.foolscapScanned = (text) => {
    if (text == null) return; // they came back without reading one
    const link = String(text).trim();
    if (PAIRING.test(link)) askToJoin(link);
    else notice('That is not a Foolscap code. On the computer, open More, Your devices, and show its code.', true);
  };
  window.FoolscapDevice.scan();
}

// Whether this device may reach others on the wi-fi. Newer phones ask
// the person first; everything else may.
const mayReachDevices = () => new Promise((answer) => {
  if (!window.FoolscapDevice?.network) return answer(true);
  window.foolscapNetwork = (granted) => answer(Boolean(granted));
  window.FoolscapDevice.network();
});
const NO_LEAVE = 'This phone has not let Foolscap reach other devices on your wi-fi, so it cannot call your computer. In the phone’s settings, under Apps, Foolscap, Permissions, allow “Nearby devices”, then try again.';

async function join(link, problem, button) {
  if (button) button.disabled = true;
  if (!(await mayReachDevices())) {
    problem.textContent = NO_LEAVE;
    if (button) button.disabled = false;
    return;
  }
  try {
    const { name } = await call('pair_join', { link });
    await loadOverview();
    notice(`Now syncing with ${name}.`, true);
    openDevices();
  } catch (err) {
    problem.textContent = sentence(err);
    if (button) button.disabled = false;
  }
}

function askForCode() {
  stopWatchingDevices();
  const box = h('input', { id: 'pair-paste', type: 'text', placeholder: 'foolscap://pair?…', autocomplete: 'off', spellcheck: false });
  const problem = h('p', { class: 'problem', role: 'alert' });
  const go = h('button', { class: 'primary', type: 'submit' }, 'Sync');
  dialog(h('form', {
    class: 'finding',
    method: 'dialog',
    onsubmit: (ev) => { ev.preventDefault(); join(box.value, problem, go); },
  },
  h('h3', {}, 'A code from another device'),
  h('label', {}, 'The line it shows', box),
  h('p', { class: 'note' }, 'What is on this device and what is on that one are put together. Nothing is taken away from either.'),
  problem,
  h('div', { class: 'buttons' }, h('button', { type: 'button', onclick: openDevices }, 'Cancel'), go)));
}

// A code arrived from the camera. Nothing is joined without a yes.
function askToJoin(link) {
  let name = 'another device';
  try { name = decodeURIComponent(/[?&]n=([^&]*)/.exec(link)?.[1] ?? '') || name; } catch { /* a name that cannot be read is no name */ }
  const problem = h('p', { class: 'problem', role: 'alert' });
  const go = h('button', { class: 'primary', id: 'pair-yes', type: 'button', onclick: () => join(link, problem, go) }, 'Sync');
  dialog(
    h('h3', { dir: 'auto' }, `Sync with ${name.slice(0, 60)}?`),
    h('p', { class: 'about-says' }, 'What is on this device and what is on that one are put together, and kept the same from now on. Nothing is taken away from either.'),
    h('p', { class: 'note' }, 'Say yes only to a code from a device of your own.'),
    problem,
    h('div', { class: 'buttons' }, h('button', { type: 'button', onclick: closeDialog }, 'No'), go),
  );
}

$('devices-open').onclick = openDevices;

// ---- Starting ----------------------------------------------------------

const started = (async () => {
  try {
    await loadOverview();
    await loadList();
    await takeUpPlaying();
    // Looking for new things, and downloading, go on behind the scenes
    // (the shell's own work); this only watches for what they bring.
    watchBehind();
    // The phone is asked to wake the app as often as it is set to look.
    if (window.FoolscapDevice?.background) {
      window.FoolscapDevice.background((await call('device')).settings['fetch-every']);
    }
  } catch (err) {
    trouble(err);
  }
})();

// A link handed to the app from outside it: pressed in a browser, shared
// from another app, or given on the command line (SPEC.md §6.3). The
// address in it, as one the app can fetch; null if there is none.
function linkIn(text) {
  const found = String(text ?? '').match(/\b(?:feed|podcast|pcast|itpc|rss|https?):\S+/i);
  if (!found) return null;
  const whole = found[0];
  // feed:https://example.org/rss and feed://example.org/rss are both written.
  const inside = whole.match(/^(?:feed|podcast|pcast|itpc|rss):\/*(https?:\/\/\S+)$/i);
  const address = inside ? inside[1] : whole.replace(/^(?:feed|podcast|pcast|itpc|rss):\/*/i, 'https://');
  return /^https?:\/\/[^/\s]+/i.test(address) ? address : null;
}
let lastLink = { address: null, at: 0 };
// Put in Discover's box and looked at, as an address typed there would
// be. Nothing is followed by opening a link.
window.foolscapOpen = async (text) => {
  // A code shown by another of the person's devices, read by the camera.
  if (PAIRING.test(String(text).trim())) {
    await started;
    if (document.body.dataset.full) closeFull();
    askToJoin(String(text).trim());
    return true;
  }
  const address = linkIn(text);
  if (!address) return false;
  // The phone may hand the same link over twice as the app starts.
  if (lastLink.address === address && Date.now() - lastLink.at < 3000) return true;
  lastLink = { address, at: Date.now() };
  await started;
  if (document.body.dataset.full) closeFull();
  closeDialog();
  await show({ discover: true });
  const box = $('omnibox');
  if (box) {
    box.value = address;
    box.oninput();
  }
  openFound(/\.opml([?#]|$)/i.test(address) ? { list: address, trail: [] } : { peek: { title: hostOf(address), address } });
  return true;
};
started.then(async () => {
  // One that was waiting when the app started.
  const waiting = window.FoolscapDevice?.link?.() || (tauri ? await tauri.core.invoke('first_link').catch(() => null) : null);
  if (waiting) window.foolscapOpen(waiting);
  // One handed to an app that was already running, on the desktop.
  tauri?.event?.listen?.('link', (ev) => window.foolscapOpen(ev.payload)).catch?.(() => {});
});
