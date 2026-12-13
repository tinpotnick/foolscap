// Mock-ups of three looks for Foolscap. Made-up data, no app code.
'use strict';

const I = (d, fill) =>
  `<svg viewBox="0 0 24 24" width="24" height="24" fill="${fill ? 'currentColor' : 'none'}" stroke="${fill ? 'none' : 'currentColor'}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${d}</svg>`;
const ICON = {
  play: I('<path d="M8 5.2v13.6a.7.7 0 0 0 1.06.6l11.1-6.8a.7.7 0 0 0 0-1.2L9.06 4.6A.7.7 0 0 0 8 5.2Z"/>', true),
  pause: I('<rect x="6" y="4.5" width="4.2" height="15" rx="1.2"/><rect x="13.8" y="4.5" width="4.2" height="15" rx="1.2"/>', true),
  back: I('<path d="M11 6.5 7 3.5v6Z" fill="currentColor"/><path d="M7.5 6.6A7.5 7.5 0 1 1 4.6 12.6"/>'),
  fwd: I('<path d="M13 6.5l4-3v6Z" fill="currentColor"/><path d="M16.500 6.600A7.500 7.500 0 1 0 19.400 12.600"/>'),
  plus: I('<path d="M12 5v14M5 12h14"/>'),
  more: I('<circle cx="5" cy="12" r="1.6"/><circle cx="12" cy="12" r="1.6"/><circle cx="19" cy="12" r="1.6"/>', true),
  sliders: I('<path d="M4 7h9m4 0h3M4 17h3m4 0h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>'),
  check: I('<path d="M5 12.5l4.500 4.500L19 7.500"/>'),
  keep: I('<path d="M7 4h10a1 1 0 0 1 1 1v15l-6-4-6 4V5a1 1 0 0 1 1-1Z"/>'),
  out: I('<path d="M14 5h5v5M19 5l-8 8M10 6H6a1 1 0 0 0-1 1v11a1 1 0 0 0 1 1h11a1 1 0 0 0 1-1v-4"/>'),
  loop: I('<path d="M17 3.500 20 6.500l-3 3M20 6.500H8a4 4 0 0 0-4 4v1M7 20.500l-3-3 3-3M4 17.500h12a4 4 0 0 0 4-4v-1"/>'),
  moon: I('<path d="M20 14.500A8 8 0 1 1 9.500 4a6.500 6.500 0 0 0 10.500 10.500Z"/>'),
  chevron: I('<path d="M15 5l-7 7 7 7"/>'),
  search: I('<circle cx="11" cy="11" r="6.500"/><path d="m20 20-4.200-4.200"/>'),
  wave: I('<path d="M4 10v4M8 7v10M12 4v16M16 8v8M20 10.500v3"/>'),
  text: I('<path d="M5 7h14M5 12h14M5 17h9"/>'),
};

// ---- Made-up things to show ---------------------------------------------

const SHELVES = [
  { id: 'news', name: 'News', hue: 'clay', count: 12, feeds: [
    { name: 'Harbour Notes', mark: 'HN', tint: 205, count: 4 },
    { name: 'The Long Field', mark: 'LF', tint: 28, count: 2 },
    { name: 'صباح الخير', mark: 'ص', tint: 150, count: 5 },
    { name: 'Small Machines', mark: 'SM', tint: 265, count: 1 },
  ] },
  { id: 'keep', name: 'Keep', hue: 'plum', feeds: [
    { name: 'Night Tapes', mark: 'NT', tint: 300 },
    { name: 'Slow Radio Hour', mark: 'SR', tint: 185 },
  ] },
  { id: 'study', name: 'Study', hue: 'moss', feeds: [
    { name: 'Arabic in Ten Minutes', mark: 'ع', tint: 95 },
    { name: 'Talking Shapes', mark: 'TS', tint: 40 },
  ] },
];
const FEED = Object.fromEntries(SHELVES.flatMap((s) => s.feeds.map((f) => [f.name, f])));

const SCENES = {
  reading: {
    shelf: 'news', sub: '12 new · newest first',
    rows: [
      { t: 'The ferry that ran on time for forty years', f: 'Harbour Notes', d: 'Today', len: '6 min read', open: true },
      { t: 'Why the canal froze', f: 'The Long Field', d: 'Today', len: '48 min', audio: true, at: 0.35, now: true },
      { t: 'هل نقرأ أقل مما كنا نقرأ؟', f: 'صباح الخير', d: 'Today', len: '4 min read' },
      { t: 'A calculator that fits in a matchbox', f: 'Small Machines', d: 'Yesterday', len: '9 min read' },
      { t: 'Salt, tax and the road to the coast', f: 'The Long Field', d: '12 Dec', len: '52 min', audio: true },
      { t: 'Notes from the fish market at five', f: 'Harbour Notes', d: '12 Dec', len: '3 min read', done: true },
      { t: 'أخبار المدينة هذا الأسبوع', f: 'صباح الخير', d: '11 Dec', len: '5 min read', done: true },
    ],
    entry: {
      t: 'The ferry that ran on time for forty years', f: 'Harbour Notes', d: 'Today', len: '6 min read', pictures: 2,
      body: `<p>For forty years the half past seven left at half past seven. Nobody on the island thought this remarkable until the winter it stopped, and then they talked of little else.</p>
<p>The boat was called the <em>Marigold</em>, though the name had worn off the bow by the time I knew her, and she was skippered for most of those years by a woman who kept the timetable in her head and a spare in the biscuit tin.</p>
<blockquote>“You don't run to the clock,” she told me. “You run so that people can stop looking at it.”</blockquote>
<p>That is the best account of a public service I have heard, and I have been turning it over since. A thing you can rely on is a thing you no longer have to think about, and what you get back is the thinking.</p>
<p>The new boat is faster. It is also late about one morning in five, which means that everybody now checks, every morning.</p>`,
    },
    player: { t: 'Why the canal froze', f: 'The Long Field', at: '16:48', left: '31:14', p: 0.35, speed: '1.2×', playing: false },
    phone: 'article',
  },
  listening: {
    shelf: 'keep', sub: '37 kept · newest first',
    rows: [
      { t: 'Night Tapes 41: Rain on the roof', f: 'Night Tapes', d: '6 Dec', len: '58 min', audio: true, times: 6, now: true, open: true, at: 0.4 },
      { t: 'Estuary at dawn', f: 'Slow Radio Hour', d: '29 Nov', len: '1h 02m', audio: true, times: 2 },
      { t: 'Night Tapes 40: Slow trains', f: 'Night Tapes', d: '22 Nov', len: '61 min', audio: true, times: 11 },
      { t: 'Night Tapes 39: Kitchen radio', f: 'Night Tapes', d: '8 Nov', len: '55 min', audio: true, times: 4 },
      { t: 'The lock-keeper’s year', f: 'The Long Field', d: 'Oct 2025', len: '47 min', audio: true, times: 1, kept: true },
      { t: 'A walk along the sea wall', f: 'Slow Radio Hour', d: '18 Oct', len: '44 min', audio: true },
      { t: 'Night Tapes 38: Late bus home', f: 'Night Tapes', d: '11 Oct', len: '59 min', audio: true, times: 7 },
    ],
    entry: {
      t: 'Night Tapes 41: Rain on the roof', f: 'Night Tapes', d: '6 Dec', len: '58 min', audio: true, heard: 'Heard 6 times, last on Thursday',
      body: `<p>An hour for a wet evening. Mostly piano and tape hiss, with one song in the middle that you will want to hear again.</p>
<p><strong>In this one</strong></p>
<p>00:00 &nbsp; Opening, rain on a tin roof<br>04:10 &nbsp; A slow piece for two pianos<br>17:32 &nbsp; The song in the middle<br>23:05 &nbsp; Field recording, a railway arch<br>41:50 &nbsp; Something to end on</p>`,
    },
    player: { t: 'Night Tapes 41: Rain on the roof', f: 'Night Tapes', at: '23:10', left: '34:50', p: 0.4, speed: '1×', playing: true },
    phone: 'now',
  },
  studying: {
    shelf: 'study', sub: '24 lessons · oldest first',
    rows: [
      { t: 'Lesson 1: The alphabet', f: 'Arabic in Ten Minutes', d: 'Sep', len: '9 min', audio: true, times: 9, done: true },
      { t: 'Lesson 2: Greetings', f: 'Arabic in Ten Minutes', d: 'Sep', len: '10 min', audio: true, times: 5, done: true },
      { t: 'Lesson 3: At the market', f: 'Arabic in Ten Minutes', d: 'Oct', len: '10 min', audio: true, times: 2, now: true, open: true, at: 0.23 },
      { t: 'Lesson 4: Numbers to twenty', f: 'Arabic in Ten Minutes', d: 'Oct', len: '11 min', audio: true },
      { t: 'Lesson 5: Asking the way', f: 'Arabic in Ten Minutes', d: 'Oct', len: '10 min', audio: true },
      { t: 'Why a circle is the hardest shape', f: 'Talking Shapes', d: 'Nov', len: '38 min', audio: true, times: 1, at: 0.6 },
      { t: 'Lesson 6: Days of the week', f: 'Arabic in Ten Minutes', d: 'Nov', len: '9 min', audio: true },
    ],
    entry: {
      t: 'Lesson 3: At the market', f: 'Arabic in Ten Minutes', d: 'October', len: '10 min', audio: true, heard: 'Heard twice, last yesterday',
      body: `<p>Buying and selling. Listen once straight through, then repeat the three exchanges until you can say them with the speaker.</p>
<p dir="rtl" class="ar">بِكَمْ هٰذا؟ &nbsp;·&nbsp; بِخَمْسَةِ دَراهِم</p>
<p>How much is this? &nbsp;·&nbsp; Five dirhams.</p>
<p dir="rtl" class="ar">أُريدُ كيلو تُفّاح، مِنْ فَضْلِك</p>
<p>I would like a kilo of apples, please.</p>`,
    },
    player: { t: 'Lesson 3: At the market', f: 'Arabic in Ten Minutes', at: '2:21', left: '7:44', p: 0.23, speed: '0.8×', playing: true, loop: [0.21, 0.26], loopWords: 'Repeating 2:14 to 2:31' },
    phone: 'list',
  },
};

// ---- Drawing ------------------------------------------------------------

const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;');
const art = (feedName, cls = '') => {
  const f = FEED[feedName];
  return `<span class="art ${cls}" style="--tint:${f.tint}" aria-hidden="true"><b>${f.mark}</b></span>`;
};
const timesWords = (n) => (n === 1 ? 'once' : n === 2 ? 'twice' : `${n} times`);

function side(scene) {
  return `<aside class="side">
    <div class="brand"><span class="mark"></span>Foolscap</div>
    <nav>${SHELVES.map((s) => `
      <a class="shelf${s.id === scene.shelf ? ' on' : ''}" data-hue="${s.hue}"><i class="dot"></i><span>${s.name}</span>${s.count ? `<em>${s.count}</em>` : ''}</a>
      <div class="feeds${s.id === scene.shelf ? ' on' : ''}">${s.feeds.map((f) => `
        <a class="feed">${art(f.name, 'tiny')}<span dir="auto">${f.name}</span>${f.count ? `<em>${f.count}</em>` : ''}</a>`).join('')}
      </div>`).join('')}
    </nav>
    <div class="side-foot"><button class="main">${ICON.plus}<span>Follow</span></button><button class="quiet" aria-label="More">${ICON.more}</button></div>
  </aside>`;
}

function row(r) {
  const cls = ['row', r.open && 'open', r.done && 'done', r.now && 'now', r.audio ? 'audio' : 'words'].filter(Boolean).join(' ');
  const badges = [
    r.times ? `<span class="times">${r.audio ? 'heard' : 'read'} ${timesWords(r.times)}</span>` : '',
    r.kept ? '<span class="kept">kept</span>' : '',
  ].join('');
  return `<li class="${cls}">
    ${art(r.f, 'cover')}
    <div class="what">
      <span class="t" dir="auto">${esc(r.t)}</span>
      <span class="m"><span class="kind">${r.audio ? ICON.wave : ICON.text}</span><span dir="auto">${r.f}</span><span>${r.d}</span><span>${r.len}</span>${badges}</span>
      ${r.at && !r.done ? `<span class="bar"><i style="width:${r.at * 100}%"></i></span>` : ''}
    </div>
    ${r.audio ? `<button class="go" aria-label="Play">${r.now ? ICON.pause : ICON.play}</button>` : `<span class="go new" aria-hidden="true"></span>`}
  </li>`;
}

function list(scene, name) {
  const shelf = SHELVES.find((s) => s.id === scene.shelf);
  return `<section class="list">
    <header><div><h2>${shelf.name}</h2><p>${scene.sub}</p></div>
      <div class="tools"><button class="quiet" aria-label="Search">${ICON.search}</button><button class="quiet" aria-label="How this shelf treats things">${ICON.sliders}</button></div></header>
    <ol>${scene.rows.map(row).join('')}</ol>
  </section>`;
}

function entry(scene) {
  const e = scene.entry;
  return `<article class="read"><div class="col">
    <p class="from">${art(e.f, 'tiny')}<span dir="auto">${e.f}</span><span>${e.d}</span><span>${e.len}</span></p>
    <h1 dir="auto">${esc(e.t)}</h1>
    <div class="acts">
      ${e.audio ? `<button class="main">${scene.player.playing ? ICON.pause : ICON.play}<span>${scene.player.playing ? 'Pause' : 'Play'}</span></button>` : ''}
      <button>${ICON.check}<span>Finished</span></button>
      <button>${ICON.keep}<span>Keep</span></button>
      <button class="quiet" aria-label="Open in browser">${ICON.out}</button>
    </div>
    ${e.heard ? `<p class="heard">${e.heard}</p>` : ''}
    ${e.pictures ? `<p class="pics"><span>${e.pictures} pictures not loaded. Loading them tells their sites you opened this.</span><button>Show them</button><button>Always on News</button></p>` : ''}
    <div class="body" dir="auto">${e.body}</div>
  </div></article>`;
}

function scrub(p) {
  return `<div class="scrub"><span>${p.at}</span>
    <div class="track"><i style="width:${p.p * 100}%"></i>${p.loop ? `<u style="left:${p.loop[0] * 100}%;width:${(p.loop[1] - p.loop[0]) * 100}%"></u>` : ''}<b style="left:${p.p * 100}%"></b></div>
    <span>−${p.left}</span></div>`;
}

function player(scene) {
  const p = scene.player;
  return `<footer class="player">
    <div class="np">${art(p.f, 'cover')}<div><strong dir="auto">${esc(p.t)}</strong><span dir="auto">${p.f}</span></div></div>
    <div class="transport"><button class="quiet" aria-label="Back">${ICON.back}</button><button class="play" aria-label="${p.playing ? 'Pause' : 'Play'}">${p.playing ? ICON.pause : ICON.play}</button><button class="quiet" aria-label="Forward">${ICON.fwd}</button></div>
    ${scrub(p)}
    <div class="chips"><button class="chip">${p.speed}</button><button class="chip${p.loop ? ' on' : ''}">${ICON.loop}<span>${p.loop ? p.loopWords : 'Repeat a stretch'}</span></button><button class="quiet" aria-label="Sleep timer">${ICON.moon}</button></div>
  </footer>`;
}

function mini(scene) {
  const p = scene.player;
  return `<div class="mini">${art(p.f, 'cover')}<div><strong dir="auto">${esc(p.t)}</strong><span>${p.at} · ${p.speed}</span></div><button class="play" aria-label="Play">${p.playing ? ICON.pause : ICON.play}</button><i style="width:${p.p * 100}%"></i></div>`;
}

function phone(scene) {
  const shelf = SHELVES.find((s) => s.id === scene.shelf);
  const status = '<div class="status"><span>9:41</span><span class="cam"></span><span>5G ▮</span></div>';
  if (scene.phone === 'article') {
    const e = scene.entry;
    return `${status}<div class="topbar"><button class="quiet">${ICON.chevron}</button><span>${shelf.name}</span><button class="quiet">${ICON.keep}</button><button class="quiet">${ICON.more}</button></div>
      <article class="read"><div class="col"><p class="from">${art(e.f, 'tiny')}<span>${e.f}</span><span>${e.d}</span></p><h1 dir="auto">${esc(e.t)}</h1>
      <p class="pics"><span>${e.pictures} pictures not loaded.</span><button>Show them</button></p><div class="body">${e.body}</div></div></article>${mini(scene)}`;
  }
  if (scene.phone === 'now') {
    const p = scene.player;
    return `${status}<div class="topbar"><button class="quiet">${ICON.chevron}</button><span>${shelf.name}</span><button class="quiet">${ICON.more}</button></div>
      <div class="nowplaying">${art(p.f, 'big')}<h1 dir="auto">${esc(p.t)}</h1><p>${p.f} · heard 6 times</p>${scrub(p)}
      <div class="transport"><button class="quiet" aria-label="Back">${ICON.back}</button><button class="play">${ICON.pause}</button><button class="quiet" aria-label="Forward">${ICON.fwd}</button></div>
      <div class="chips"><button class="chip">${p.speed}</button><button class="chip">${ICON.loop}<span>Repeat a stretch</span></button><button class="chip">${ICON.moon}<span>Sleep</span></button></div></div>`;
  }
  return `${status}<div class="tabs">${SHELVES.map((s) => `<a class="${s.id === scene.shelf ? 'on' : ''}" data-hue="${s.hue}">${s.name}${s.count ? `<em>${s.count}</em>` : ''}</a>`).join('')}<button class="quiet">${ICON.plus}</button></div>
    <section class="list"><header><div><h2>${shelf.name}</h2><p>${scene.sub}</p></div><div class="tools"><button class="quiet">${ICON.sliders}</button></div></header><ol>${scene.rows.slice(0, 6).map(row).join('')}</ol></section>
    <div class="mini loopy">${art(scene.player.f, 'cover')}<div><strong dir="auto">${esc(scene.player.t)}</strong><span>${scene.player.loopWords ?? scene.player.at} · ${scene.player.speed}</span></div><button class="play">${ICON.pause}</button><i style="width:${scene.player.p * 100}%"></i></div>`;
}

function draw() {
  const scene = SCENES[state.scene];
  const hue = SHELVES.find((s) => s.id === scene.shelf).hue;
  for (const el of document.querySelectorAll('.win')) {
    el.dataset.hue = hue;
    el.innerHTML = `<div class="titlebar"><i></i><i></i><i></i><span>Foolscap</span></div><div class="panes">${side(scene)}${list(scene)}${entry(scene)}</div>${player(scene)}`;
  }
  for (const el of document.querySelectorAll('.phone')) {
    el.dataset.hue = hue;
    el.dataset.screen = scene.phone;
    el.innerHTML = phone(scene);
  }
  document.documentElement.dataset.theme = state.theme;
  for (const b of document.querySelectorAll('#scene button')) b.setAttribute('aria-pressed', b.dataset.scene === state.scene);
  for (const b of document.querySelectorAll('#theme button')) b.setAttribute('aria-pressed', b.dataset.theme === state.theme);
}

// ---- Icons --------------------------------------------------------------

const MARKS = [
  { name: '1. The margin', why: 'A sheet of foolscap: the red margin and three ruled lines. The lines are also a list, and a sound.',
    svg: `<rect width="512" height="512" fill="#f7f2e8"/><rect x="150" width="16" height="512" fill="#c0463a"/>
      <g fill="#26221c"><rect x="214" y="160" width="196" height="40" rx="20"/><rect x="214" y="236" width="128" height="40" rx="20"/><rect x="214" y="312" width="168" height="40" rx="20"/></g>` },
  { name: '2. The fool’s cap', why: 'The watermark the paper was named after. Three floppy points, three bells. The one with character.',
    svg: `<rect width="512" height="512" fill="#c0463a"/>
      <g fill="#fbf6ea"><path d="M150 344C150 262 128 214 78 238C104 150 204 150 234 252C238 190 248 140 256 104C264 140 274 190 278 252C308 150 408 150 434 238C384 214 362 262 362 344Z"/>
      <rect x="138" y="354" width="236" height="44" rx="22"/><circle cx="72" cy="262" r="25"/><circle cx="256" cy="92" r="25"/><circle cx="440" cy="262" r="25"/></g>` },
  { name: '3. Play on paper', why: 'A sheet with the margin and a play button. Says “player” at once; the least original.',
    svg: `<rect width="512" height="512" fill="#26221c"/><rect x="120" y="92" width="272" height="328" rx="30" fill="#f7f2e8"/><rect x="176" y="92" width="12" height="328" fill="#c0463a"/>
      <path d="M232 196v120a8 8 0 0 0 12 7l100-60a8 8 0 0 0 0-14l-100-60a8 8 0 0 0-12 7Z" fill="#26221c"/>` },
  { name: '4. The letter', why: 'An italic f against the margin. Quiet and bookish; pairs with look A.',
    svg: `<rect width="512" height="512" fill="#f7f2e8"/><rect x="132" width="14" height="512" fill="#c0463a"/>
      <text x="290" y="372" text-anchor="middle" font-family="Newsreader, Georgia, serif" font-style="italic" font-weight="560" font-size="380" fill="#26221c">f</text>` },
  { name: '5. The shelf', why: 'Three covers standing on a shelf, in the three shelf colours. They are also the bars of a sound.',
    svg: `<rect width="512" height="512" fill="#f8ece7"/><rect x="92" y="372" width="328" height="26" rx="13" fill="#2b1d18"/>
      <rect x="122" y="204" width="80" height="160" rx="18" fill="#be502d"/><rect x="216" y="150" width="80" height="214" rx="18" fill="#8f4d9a"/><rect x="310" y="240" width="80" height="124" rx="18" fill="#3f7a4a"/>` },
  { name: '6. The F', why: 'An F made of a margin and two ruled lines, in round strokes. Simple, and reads at any size.',
    svg: `<rect width="512" height="512" fill="#be502d"/>
      <g fill="#fff7f0"><rect x="164" y="118" width="58" height="276" rx="29"/><rect x="164" y="118" width="206" height="58" rx="29"/><rect x="164" y="230" width="156" height="58" rx="29"/></g>` },
  { name: '7. Hear and read', why: 'A play button and lines of words: the two halves of the app, side by side.',
    svg: `<rect width="512" height="512" fill="#2b1d18"/>
      <path d="M108 172v168a12 12 0 0 0 18 10l134-84a12 12 0 0 0 0-20l-134-84a12 12 0 0 0-18 10Z" fill="#e8734f"/>
      <g fill="#fff7f0"><rect x="300" y="180" width="116" height="34" rx="17"/><rect x="300" y="239" width="84" height="34" rx="17"/><rect x="300" y="298" width="104" height="34" rx="17"/></g>` },
  { name: '8. The sheet', why: 'A sheet of paper with its corner turned, and sound on it. Says “things to hear, kept like paper”.',
    svg: `<rect width="512" height="512" fill="#be502d"/>
      <path d="M168 100h130l78 78v214a24 24 0 0 1-24 24H168a24 24 0 0 1-24-24V124a24 24 0 0 1 24-24Z" fill="#fff7f0"/><path d="M298 100v54a24 24 0 0 0 24 24h54Z" fill="#f1c4b1"/>
      <g fill="#be502d"><rect x="184" y="296" width="30" height="76" rx="15"/><rect x="232" y="236" width="30" height="136" rx="15"/><rect x="280" y="268" width="30" height="104" rx="15"/><rect x="328" y="312" width="30" height="60" rx="15"/></g>` },
  { name: '5a. Books, one leaning', why: 'Flat-topped spines with bands, and one book leaning on the rest. Four shelf colours.',
    svg: `<rect width="512" height="512" fill="#f8ece7"/><rect x="84" y="372" width="344" height="26" rx="13" fill="#2b1d18"/><rect x="112" y="176" width="60" height="196" rx="7" fill="#be502d"/><rect x="112" y="202" width="60" height="12" fill="#fff7f0" opacity="0.75"/><rect x="112" y="332" width="60" height="12" fill="#fff7f0" opacity="0.75"/><rect x="178" y="140" width="46" height="232" rx="7" fill="#8f4d9a"/><rect x="178" y="166" width="46" height="12" fill="#fff7f0" opacity="0.75"/><rect x="178" y="332" width="46" height="12" fill="#fff7f0" opacity="0.75"/><rect x="230" y="204" width="68" height="168" rx="7" fill="#3f7a4a"/><rect x="230" y="230" width="68" height="12" fill="#fff7f0" opacity="0.75"/><rect x="230" y="332" width="68" height="12" fill="#fff7f0" opacity="0.75"/><g transform="rotate(18 368 372)"><rect x="318" y="168" width="50" height="204" rx="7" fill="#c98a1b"/><rect x="318" y="194" width="50" height="12" fill="#fff7f0" opacity="0.75"/><rect x="318" y="332" width="50" height="12" fill="#fff7f0" opacity="0.75"/></g>` },
  { name: '5b. Three books', why: 'The same with fewer, larger books, so it holds up small.',
    svg: `<rect width="512" height="512" fill="#f8ece7"/><rect x="84" y="372" width="344" height="26" rx="13" fill="#2b1d18"/><rect x="128" y="160" width="64" height="212" rx="7" fill="#be502d"/><rect x="128" y="186" width="64" height="12" fill="#fff7f0" opacity="0.75"/><rect x="128" y="332" width="64" height="12" fill="#fff7f0" opacity="0.75"/><rect x="198" y="196" width="52" height="176" rx="7" fill="#8f4d9a"/><rect x="198" y="222" width="52" height="12" fill="#fff7f0" opacity="0.75"/><rect x="198" y="332" width="52" height="12" fill="#fff7f0" opacity="0.75"/><g transform="rotate(20 328 372)"><rect x="270" y="150" width="58" height="222" rx="7" fill="#3f7a4a"/><rect x="270" y="176" width="58" height="12" fill="#fff7f0" opacity="0.75"/><rect x="270" y="332" width="58" height="12" fill="#fff7f0" opacity="0.75"/></g>` },
  { name: '5c. Standing and stacked', why: 'Two standing, two lying flat. Nothing a chart does.',
    svg: `<rect width="512" height="512" fill="#f8ece7"/><rect x="84" y="372" width="344" height="26" rx="13" fill="#2b1d18"/><rect x="112" y="150" width="62" height="222" rx="7" fill="#be502d"/><rect x="112" y="176" width="62" height="12" fill="#fff7f0" opacity="0.75"/><rect x="112" y="332" width="62" height="12" fill="#fff7f0" opacity="0.75"/><rect x="180" y="190" width="50" height="182" rx="7" fill="#8f4d9a"/><rect x="180" y="216" width="50" height="12" fill="#fff7f0" opacity="0.75"/><rect x="180" y="332" width="50" height="12" fill="#fff7f0" opacity="0.75"/><rect x="246" y="324" width="172" height="48" rx="7" fill="#3f7a4a"/><rect x="270" y="324" width="12" height="48" fill="#fff7f0" opacity=".75"/><rect x="380" y="324" width="12" height="48" fill="#fff7f0" opacity=".75"/><rect x="262" y="276" width="150" height="48" rx="7" fill="#c98a1b"/><rect x="286" y="276" width="12" height="48" fill="#fff7f0" opacity=".75"/><rect x="374" y="276" width="12" height="48" fill="#fff7f0" opacity=".75"/>` },
  { name: '5d. One colour', why: 'Books in paper white on clay. Simplest; loses the shelf colours.',
    svg: `<rect width="512" height="512" fill="#be502d"/><rect x="84" y="372" width="344" height="26" rx="13" fill="#fff7f0"/><rect x="118" y="172" width="62" height="200" rx="7" fill="#fff7f0"/><rect x="118" y="198" width="62" height="12" fill="#be502d" opacity="1"/><rect x="118" y="332" width="62" height="12" fill="#be502d" opacity="1"/><rect x="186" y="136" width="48" height="236" rx="7" fill="#fff7f0"/><rect x="186" y="162" width="48" height="12" fill="#be502d" opacity="1"/><rect x="186" y="332" width="48" height="12" fill="#be502d" opacity="1"/><rect x="240" y="200" width="66" height="172" rx="7" fill="#fff7f0"/><rect x="240" y="226" width="66" height="12" fill="#be502d" opacity="1"/><rect x="240" y="332" width="66" height="12" fill="#be502d" opacity="1"/><g transform="rotate(18 374 372)"><rect x="324" y="170" width="50" height="202" rx="7" fill="#fff7f0"/><rect x="324" y="196" width="50" height="12" fill="#be502d" opacity="1"/><rect x="324" y="332" width="50" height="12" fill="#be502d" opacity="1"/></g>` },
  { name: '5b, finished', why: 'Larger in the tile. The third book now leans on the corner of the second and stands on the shelf.',
    svg: `<rect width="512" height="512" fill="#f8ece7"/><rect x="72" y="384" width="368" height="28" rx="14" fill="#2b1d18"/><rect x="96" y="132" width="76" height="252" rx="8" fill="#be502d"/><rect x="96" y="162" width="76" height="14" fill="#fff7f0" opacity=".8"/><rect x="96" y="338" width="76" height="14" fill="#fff7f0" opacity=".8"/><rect x="180" y="188" width="64" height="196" rx="8" fill="#8f4d9a"/><rect x="180" y="218" width="64" height="14" fill="#fff7f0" opacity=".8"/><rect x="180" y="338" width="64" height="14" fill="#fff7f0" opacity=".8"/><g transform="rotate(-22 323.2 384)"><rect x="323.2" y="132" width="66" height="252" rx="8" fill="#3f7a4a"/><rect x="323.2" y="162" width="66" height="14" fill="#fff7f0" opacity=".8"/><rect x="323.2" y="338" width="66" height="14" fill="#fff7f0" opacity=".8"/></g>` },
  { name: '5c, finished', why: 'The same treatment for the standing and stacked books, to compare.',
    svg: `<rect width="512" height="512" fill="#f8ece7"/><rect x="72" y="384" width="368" height="28" rx="14" fill="#2b1d18"/><rect x="92" y="128" width="76" height="256" rx="8" fill="#be502d"/><rect x="92" y="158" width="76" height="14" fill="#fff7f0" opacity=".8"/><rect x="92" y="338" width="76" height="14" fill="#fff7f0" opacity=".8"/><rect x="176" y="180" width="62" height="204" rx="8" fill="#8f4d9a"/><rect x="176" y="210" width="62" height="14" fill="#fff7f0" opacity=".8"/><rect x="176" y="338" width="62" height="14" fill="#fff7f0" opacity=".8"/><rect x="250" y="328" width="176" height="56" rx="8" fill="#3f7a4a"/><rect x="280" y="328" width="14" height="56" fill="#fff7f0" opacity=".8"/><rect x="380" y="328" width="14" height="56" fill="#fff7f0" opacity=".8"/><rect x="264" y="272" width="148" height="56" rx="8" fill="#c98a1b"/><rect x="294" y="272" width="14" height="56" fill="#fff7f0" opacity=".8"/><rect x="366" y="272" width="14" height="56" fill="#fff7f0" opacity=".8"/>` },
];

function drawIcons() {
  const svg = (m, cls) => `<svg class="${cls}" viewBox="0 0 512 512" role="img" aria-label="${m.name}">${m.svg}</svg>`;
  document.getElementById('icons').innerHTML = MARKS.map((m) => `
    <figure><div class="sizes">${svg(m, 'sq')}${svg(m, 'round')}${svg(m, 'sm')}${svg(m, 'xs')}</div>
    <figcaption><strong>${m.name}</strong><span>${m.why}</span></figcaption></figure>`).join('');
}

const state = { scene: 'reading', theme: matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light' };
document.getElementById('scene').onclick = (e) => { const b = e.target.closest('button'); if (b) { state.scene = b.dataset.scene; draw(); } };
document.getElementById('theme').onclick = (e) => { const b = e.target.closest('button'); if (b) { state.theme = b.dataset.theme; draw(); } };
draw();
drawIcons();
