// What every screen test starts from: a device that is a bridge process
// with a store of its own in a scratch folder, sample feeds and a sample
// recording it serves itself (so nothing touches the internet), and a page
// that fails the test if the interface throws or logs an error.
import { test as base, expect } from '@playwright/test';
import { spawn } from 'node:child_process';
import { mkdtempSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const BRIDGE = path.join(root, 'target/debug/examples/bridge');
const UI = path.join(root, 'app/ui');

export const WIDE = { width: 1280, height: 800 };
export const PHONE = { width: 400, height: 860 };

function freePort() {
  return new Promise((resolve, reject) => {
    const server = net.createServer();
    server.once('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const { port } = server.address();
      server.close(() => resolve(port));
    });
  });
}

/// A quiet tone as a WAV file: enough to play, seek in and finish.
function tone(seconds) {
  const rate = 8000;
  const samples = rate * seconds;
  const buffer = Buffer.alloc(44 + samples * 2);
  buffer.write('RIFF', 0);
  buffer.writeUInt32LE(36 + samples * 2, 4);
  buffer.write('WAVEfmt ', 8);
  buffer.writeUInt32LE(16, 16);
  buffer.writeUInt16LE(1, 20);
  buffer.writeUInt16LE(1, 22);
  buffer.writeUInt32LE(rate, 24);
  buffer.writeUInt32LE(rate * 2, 28);
  buffer.writeUInt16LE(2, 32);
  buffer.writeUInt16LE(16, 34);
  buffer.write('data', 36);
  buffer.writeUInt32LE(samples * 2, 40);
  for (let i = 0; i < samples; i++) buffer.writeInt16LE(Math.round(800 * Math.sin((i * 2 * Math.PI * 220) / rate)), 44 + i * 2);
  return buffer;
}

const rfc822 = (daysAgo) => new Date(Date.now() - daysAgo * 86400000).toUTCString();

export function podcast(base, extraLessons = []) {
  const item = (n, title, daysAgo) => `
    <item>
      <title>${title}</title>
      <guid isPermaLink="false">lesson-${n}</guid>
      <pubDate>${rfc822(daysAgo)}</pubDate>
      <description>&lt;p&gt;Notes for lesson ${n}.&lt;/p&gt;</description>
      <enclosure url="${base}extra/tone.wav?lesson=${n}" length="320044" type="audio/wav"/>
      <itunes:duration>0:20</itunes:duration>
    </item>`;
  return `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd"><channel>
  <title>Arabic in Ten Minutes</title><link>${base}extra/</link><description>Short lessons for the bus.</description>
  <itunes:author>Layla and Sam</itunes:author><itunes:image href="${base}extra/cover.png"/>
  ${extraLessons.map((n) => item(n, `Lesson ${n}: Something new`, 0)).join('')}${item(3, 'Lesson 3: At the market', 1)}${item(2, 'Lesson 2: Greetings', 8)}${item(1, 'Lesson 1: The alphabet', 15)}
</channel></rss>`;
}

function blog(base) {
  const entry = (slug, title, daysAgo, html) => `
  <entry><title>${title}</title><id>${base}extra/${slug}</id><link href="/extra/${slug}"/>
    <published>${new Date(Date.now() - daysAgo * 86400000).toISOString()}</published>
    <updated>${new Date(Date.now() - daysAgo * 86400000).toISOString()}</updated>
    <content type="html">${html.replace(/&/g, '&amp;').replace(/</g, '&lt;')}</content></entry>`;
  return `<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom"><title>A Small Blog</title><link href="${base}extra/"/><id>${base}extra/</id>
  <updated>${new Date().toISOString()}</updated>
  ${entry('keeping', 'On keeping things', 2, '<p onclick="window.stolen = 1">A scrapbook is a kind of memory.</p><script>window.stolen = 1</script><img src="pixel.png" onerror="window.stolen = 1"><p><a href="elsewhere">Read on</a></p>')}
  ${entry('arabic', 'لماذا نتعلم العربية', 5, '<p>لأنها لغة جميلة.</p>')}
  ${entry('first', 'First post', 30, '<p>Hello.</p>')}
  ${entry('older', 'Before the first', 60, '<p>Older still.</p>')}
</feed>`;
}

// A news site whose feed carries only the opening of each story; the
// whole of each is on a page of its own, among menus and adverts.
const STORIES = [
  ['canal', 'The canal that froze', 1],
  ['ferry', 'The ferry that ran on time', 2],
  ['market', 'Notes from the fish market', 40],
  ['bridge', 'The year the old bridge went', 90],
];
const filler = (about) => Array.from({ length: 5 }, (_, n) =>
  `<p>Paragraph ${n + 1} about ${about}. It says a good deal more than the feed had room for, and goes on for long enough to be plainly the body of the piece and not a caption or a menu.</p>`).join('');
function news(base) {
  return `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0"><channel><title>The Long Field</title><link>${base}extra/</link><description>Slow news.</description>
  ${STORIES.map(([slug, title, daysAgo]) => `<item><title>${title}</title><guid>${slug}</guid><link>${base}extra/${slug}.html</link>
    <pubDate>${rfc822(daysAgo)}</pubDate><description>The opening of ${title.toLowerCase()}. Read more on our site.</description></item>`).join('')}
</channel></rss>`;
}
const storyPage = (title, slug) => `<!doctype html><html lang="en"><head><meta charset="utf-8"><title>${title}</title><script>window.stolen = 1</script></head><body>
<nav><a href="/">Home</a> <a href="/donate">Donate today</a></nav><aside>Subscribe now for half price.</aside>
<main><article><h1>${title}</h1>${filler(title.toLowerCase())}<p><img src="pixel.png" alt=""></p><p>The last line of ${slug}, which the feed never carried.</p></article></main>
<footer>Copyright. <a href="/cookies">Cookies</a></footer></body></html>`;

// Twenty seconds of silence as an MP3: frames of 128 kbit/s at 44.1 kHz
// with nothing in them. It is here so that cutting a clip can be tested;
// the tone above is a WAV, which cannot be cut by copying frames.
function silence(seconds) {
  const frame = Buffer.alloc(417);
  frame.set([0xff, 0xfb, 0x90, 0x00]);
  return Buffer.concat(Array.from({ length: Math.ceil(seconds / (1152 / 44100)) }, () => frame));
}
const mp3cast = (base) => `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:itunes="http://www.itunes.com/dtds/podcast-1.0.dtd"><channel>
  <title>Quiet Hours</title><link>${base}extra/</link><description>Nothing much.</description>
  <item><title>An hour of quiet</title><guid isPermaLink="false">quiet-1</guid><pubDate>${rfc822(1)}</pubDate>
    <enclosure url="${base}extra/quiet.mp3" length="320000" type="audio/mpeg"/><itunes:duration>0:20</itunes:duration></item>
</channel></rss>`;

// Lists, as their keepers would publish them: an index that points to a
// list by a path alone, and that list, naming the sample feeds.
const listFile = (title, keeper, body) => `<?xml version="1.0" encoding="UTF-8"?>
<opml version="2.0"><head><title>${title}</title>${keeper ? `<ownerName>${keeper}</ownerName>` : ''}</head><body>${body}</body></opml>`;
const INDEX_LIST = listFile('The open index', 'People who use Foolscap',
  '<outline text="By subject"><outline type="include" text="Short lists" url="short.opml" description="A few things to begin with."/></outline>');
export const shortList = (base, names = ['podcast', 'blog']) => listFile('Short lists', 'Ada', names.map((n) => ({
  podcast: `<outline type="rss" text="Arabic in Ten Minutes" xmlUrl="${base}extra/podcast.xml" imageUrl="${base}extra/cover.png" description="Short lessons for the bus."/>`,
  blog: `<outline type="rss" text="A Small Blog" xmlUrl="${base}extra/blog.xml"/>`,
  news: `<outline type="rss" text="The Long Field" xmlUrl="${base}extra/news.xml" description="Slow news."/>`,
}[n])).join(''));

class Device {
  constructor(port, dir, child) {
    Object.assign(this, { port, dir, child, url: `http://127.0.0.1:${port}/` });
    this.podcast = `${this.url}extra/podcast.xml`;
    this.blog = `${this.url}extra/blog.xml`;
    this.extra = path.join(dir, 'extra');
    this.news = `${this.url}extra/news.xml`;
    this.quiet = `${this.url}extra/quiet.xml`;
    this.index = `${this.url}extra/index.opml`;
    this.short = `${this.url}extra/short.opml`;
  }

  /// One of the shell's commands, as the interface would call it.
  async call(command, args = {}) {
    const reply = await (await fetch(`${this.url}call`, { method: 'POST', body: JSON.stringify({ command, args }) })).json();
    if ('error' in reply) throw new Error(`${command}: ${reply.error}`);
    return reply.ok;
  }

  /// Follow a sample feed without the screens. Gives its id.
  async follow(address, shelf = 'news') {
    return (await this.call('follow', { address, shelf })).feed;
  }

  async entries(args) {
    return (await this.call('entries', { everything: true, ...args })).entries;
  }
}

// A second device beside the first: a store of its own, the same feeds
// within reach. The test that starts one stops it.
export async function another(device) {
  const port = await freePort();
  const dir = path.join(device.dir, `other-${port}`);
  const child = spawn(BRIDGE, [path.join(dir, 'store'), UI, String(port), device.extra], { stdio: 'ignore', env: { ...process.env, FOOLSCAP_TICK_MS: '150', FOOLSCAP_STAY_HOME: '1' } });
  const other = new Device(port, dir, child);
  await expect.poll(() => fetch(other.url).then((r) => r.ok, () => false), { timeout: 10_000 }).toBe(true);
  return other;
}

export const test = base.extend({
  device: async ({}, use) => {
    const dir = mkdtempSync(path.join(os.tmpdir(), 'foolscap-screens-'));
    const port = await freePort();
    const extra = path.join(dir, 'extra');
    mkdirSync(extra);
    const baseUrl = `http://127.0.0.1:${port}/`;
    writeFileSync(path.join(extra, 'tone.wav'), tone(20));
    writeFileSync(path.join(extra, 'podcast.xml'), podcast(baseUrl));
    writeFileSync(path.join(extra, 'blog.xml'), blog(baseUrl));
    writeFileSync(path.join(extra, 'news.xml'), news(baseUrl));
    writeFileSync(path.join(extra, 'quiet.mp3'), silence(20));
    writeFileSync(path.join(extra, 'quiet.xml'), mp3cast(baseUrl));
    writeFileSync(path.join(extra, 'index.opml'), INDEX_LIST);
    writeFileSync(path.join(extra, 'short.opml'), shortList(baseUrl));
    // What Apple's catalogue would answer, whatever it is asked.
    writeFileSync(path.join(extra, 'catalogue.json'), JSON.stringify({ results: [
      { collectionName: 'Arabic in Ten Minutes', artistName: 'Layla and Sam', feedUrl: `${baseUrl}extra/podcast.xml`, primaryGenreName: 'Education' },
      { collectionName: 'The Long Field', artistName: 'A Field Somewhere', feedUrl: `${baseUrl}extra/news.xml`, artworkUrl100: `${baseUrl}extra/cover.png`, primaryGenreName: 'News' },
    ] }));
    // And fyyd, the other catalogue: one thing Apple has too, one it has not.
    writeFileSync(path.join(extra, 'fyyd.json'), JSON.stringify({ status: 1, data: [
      { title: 'The Long Field', xmlURL: `${baseUrl}extra/news.xml`, author: 'A Field Somewhere', imgURL: 'None' },
      { title: 'A Quiet Hour', xmlURL: `${baseUrl}extra/quiet.xml`, author: 'None', thumbImageURL: `${baseUrl}extra/cover.png` },
    ] }));
    for (const [slug, title] of STORIES) writeFileSync(path.join(extra, `${slug}.html`), storyPage(title, slug));
    const pixel = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg==', 'base64');
    writeFileSync(path.join(extra, 'pixel.png'), pixel);
    // The podcast's cover. The blog has none, and its site has no icon.
    writeFileSync(path.join(extra, 'cover.png'), pixel);
    // The work behind the scenes looks around several times a second here,
    // where the app waits half a minute.
    const child = spawn(BRIDGE, [path.join(dir, 'store'), UI, String(port), extra], { stdio: 'ignore', env: { ...process.env, FOOLSCAP_TICK_MS: '150', FOOLSCAP_STAY_HOME: '1', FOOLSCAP_INDEX: `${baseUrl}extra/index.opml`, FOOLSCAP_CATALOGUE: `${baseUrl}extra/catalogue.json?term=`, FOOLSCAP_FYYD: `${baseUrl}extra/fyyd.json?title=` } });
    const device = new Device(port, dir, child);
    await expect.poll(() => fetch(device.url).then((r) => r.ok, () => false), { timeout: 10_000 }).toBe(true);
    await use(device);
    child.kill();
    rmSync(dir, { recursive: true, force: true });
  },

  page: async ({ page }, use) => {
    const faults = [];
    page.on('pageerror', (e) => faults.push(String(e)));
    page.on('console', (m) => { if (m.type() === 'error') faults.push(m.text()); });
    await page.setViewportSize(WIDE);
    await use(page);
    expect(faults, 'the interface threw or logged an error').toEqual([]);
  },
});

export { expect };

/// The player's own state, read from the page.
export const playing = (page) => page.evaluate(() => {
  const a = document.getElementById('audio');
  return { at: a.currentTime, paused: a.paused, rate: a.playbackRate, ended: a.ended, length: a.duration };
});

/// Press something in an entry's menu, the three dots under its title.
/// The page may be drawn again while the menu is opening, so try until
/// the press lands.
export async function more(page, name) {
  await expect(async () => {
    if (!(await page.locator('#entry-menu').isVisible())) await page.locator('#entry-more').click({ timeout: 1000 });
    await page.locator('#entry-menu').getByRole('button', { name, exact: true }).click({ timeout: 1000 });
  }).toPass({ timeout: 10000 });
}

/// What an entry's menu offers, without pressing anything.
export async function offered(page) {
  if (!(await page.locator('#entry-menu').isVisible())) await page.locator('#entry-more').click();
  const names = await page.locator('#entry-menu button').allTextContents();
  await page.keyboard.press('Escape');
  return names;
}
