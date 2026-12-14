// Clips and the scrapbook: keeping a bit of what is heard or read.
import { readdirSync } from 'node:fs';
import path from 'node:path';
import { test, expect, playing, more } from './helpers.js';

const row = (page, title) => page.locator('#entries li', { hasText: title });
const downloads = (device) => readdirSync(path.join(device.dir, 'store', 'downloads'));
const scrapbook = (page) => page.locator('#shelf-list .scrap');

test('the last half minute is kept in one press, then noted, filed, played and taken out', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep'); // Keep downloads nothing by itself
  await page.goto(device.url);
  await expect(scrapbook(page).locator('.count')).toHaveCount(0);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await row(page, 'Lesson 3').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(3.2);
  await page.getByRole('button', { name: 'Keep the last 30 s' }).click();
  await expect(page.locator('#clip-toast span')).toHaveText(/^Kept 0:00 to 0:0[3-5] in the scrapbook\.$/);
  await expect(scrapbook(page).locator('.count')).toHaveText('1');
  // The episode plays on, and is brought onto the device for the clip to play from.
  expect((await playing(page)).paused).toBe(false);
  await expect.poll(() => downloads(device).length).toBe(1);
  await page.getByRole('button', { name: 'Pause', exact: true }).click();

  await scrapbook(page).click();
  await expect(page.locator('#list-heading')).toHaveText('Scrapbook');
  await expect(page.locator('#entries li .title')).toHaveText(['A bit of Lesson 3: At the market']);
  await page.locator('#entries li').click();
  await expect(page.locator('#entry-body h2')).toHaveText('A bit of Lesson 3: At the market');
  await expect(page.locator('#entry-body .state')).toContainText('Plays from the episode, which is kept for it');

  // A note, and a heading made on the spot.
  await page.getByLabel('Your note').fill('Prices at the market');
  await page.getByLabel('Your note').blur();
  await expect(page.locator('#entry-body h2')).toHaveText('Prices at the market');
  await page.getByLabel('A new heading').fill('Market');
  await page.getByLabel('A new heading').press('Enter');
  await expect(row(page, 'Prices at the market').locator('.meta b')).toHaveText('Market');
  await expect(page.locator('#about .chip')).toHaveText(['Everything1', 'Market1']);
  // Its end is moved a second earlier.
  const before = (await device.call('clips')).clips[0];
  await page.getByRole('button', { name: 'End a second earlier' }).click();
  await expect.poll(async () => (await device.call('clips')).clips[0].to).toBeCloseTo(before.to - 1, 3);

  // It plays over and over, and never past its end. Nothing is recorded against the episode.
  await page.locator('#entry-body').getByRole('button', { name: 'Play', exact: true }).click();
  await expect(page.locator('#now-title')).toHaveText('Prices at the market');
  await expect(page.locator('#now-feed')).toHaveText('Lesson 3: At the market · Scrapbook');
  const end = before.to - 1;
  for (let n = 0; n < 12; n++) {
    await page.waitForTimeout(300);
    expect((await playing(page)).at).toBeLessThan(end + 0.4);
  }
  expect((await playing(page)).paused).toBe(false);
  await expect(page.getByRole('button', { name: 'Keep the last 30 s' })).toBeHidden();
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
  expect((await device.entries({ shelf: 'keep' })).find((e) => e.title.startsWith('Lesson 3')).times).toBe(0);

  await page.getByRole('button', { name: 'Take out of the scrapbook' }).click();
  await page.getByRole('button', { name: 'Take it out' }).click();
  await expect(page.locator('#entries')).toContainText('Nothing is kept yet.');
  await expect(scrapbook(page).locator('.count')).toHaveCount(0);
  // The episode is no longer held for it: it is spare, to go when room is wanted.
  expect((await device.call('clips')).clips).toEqual([]);
});

test('a stretch being repeated is kept as it is, with its ends moved, a note and a heading', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await row(page, 'Lesson 1').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(1);
  await expect(page.getByRole('button', { name: 'Keep this bit' })).toBeHidden();
  await page.getByRole('button', { name: 'Repeat from here' }).click();
  await page.waitForTimeout(1600);
  await page.getByRole('button', { name: 'to here' }).click();
  await expect(page.getByRole('button', { name: 'Keep the last 30 s' })).toBeHidden();
  await page.getByRole('button', { name: 'Keep this bit' }).click();

  const dialog = page.locator('dialog');
  await expect(dialog.locator('h3')).toHaveText('Keep this bit');
  const said = await dialog.locator('.trim b').textContent();
  await dialog.getByRole('button', { name: 'End a second later' }).click();
  await expect(dialog.locator('.trim b')).not.toHaveText(said);
  await dialog.getByLabel('A note').fill('The first letters');
  await dialog.getByLabel('A new heading').fill('Alphabet');
  await dialog.getByLabel('A new heading').press('Enter');
  await expect(dialog.locator('.chip')).toHaveText(['Alphabet']);
  await expect(dialog.locator('.chip')).toHaveAttribute('aria-pressed', 'true');
  await dialog.getByRole('button', { name: 'Keep', exact: true }).click();
  await expect(page.locator('#notice')).toHaveText('Kept in the scrapbook.');
  await page.getByRole('button', { name: 'Pause', exact: true }).click();

  const [clip] = (await device.call('clips')).clips;
  expect(clip.note).toBe('The first letters');
  expect(clip.headings).toEqual(['Alphabet']);
  expect(clip.to - clip.from).toBeGreaterThan(2.1); // 1.6 seconds at Study's speed, and the second added

  // The episode says what was kept from it.
  await row(page, 'Lesson 1').click();
  await expect(page.locator('#entry-body .kept-from h3')).toHaveText('Kept from this · 1');
  await expect(page.locator('#entry-body .kept-from .title')).toHaveText('The first letters');
  await page.locator('#entry-body .kept-from li').click();
  await expect(page.locator('#entry-body h2')).toHaveText('The first letters');
  // And the clip leads back to the place it was cut from.
  await page.getByRole('button', { name: 'Go there' }).click();
  await expect(page.locator('#entry-body h2')).toHaveText('Lesson 1: The alphabet');
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(clip.from - 0.1);
  expect((await playing(page)).at).toBeLessThan(clip.from + 3);
  await page.getByRole('button', { name: 'Pause', exact: true }).first().click();
});

test('a passage is kept by selecting it, and stays marked in the article', async ({ page, device }) => {
  await device.follow(device.blog, 'keep');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.locator('#entries').getByText('On keeping things').click();
  await expect(page.locator('#keep-passage')).toBeHidden();
  // Select "scrapbook is a kind" as a person would.
  await page.locator('.words p').first().evaluate((p) => {
    const text = p.firstChild;
    const at = text.nodeValue.indexOf('scrapbook is a kind');
    const range = document.createRange();
    range.setStart(text, at);
    range.setEnd(text, at + 'scrapbook is a kind'.length);
    const sel = document.getSelection();
    sel.removeAllRanges();
    sel.addRange(range);
  });
  await expect(page.locator('#keep-passage')).toBeVisible();
  await page.locator('#keep-passage').click();
  const dialog = page.locator('dialog');
  await expect(dialog.locator('blockquote')).toHaveText('scrapbook is a kind');
  await dialog.getByLabel('A note').fill('Nicely put');
  await dialog.getByRole('button', { name: 'Keep', exact: true }).click();
  await expect(page.locator('.words mark')).toHaveText('scrapbook is a kind');
  await expect(page.locator('.words')).toContainText('A scrapbook is a kind of memory.');
  await expect(page.locator('#entry-body .kept-from h3')).toHaveText('Kept from this · 1');
  await expect(page.locator('#keep-passage')).toBeHidden();

  // Opened again another day, it is still marked.
  await page.reload();
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.locator('#entries').getByText('On keeping things').click();
  await expect(page.locator('.words mark')).toHaveText('scrapbook is a kind');

  // In the scrapbook it is words, with the note; there is nothing to play.
  await page.locator('#shelf-list .scrap').click();
  await expect(page.locator('#entries li .title')).toHaveText('scrapbook is a kind');
  await expect(page.locator('#entries li .mine')).toHaveText('Nicely put');
  await expect(page.locator('#entries li .play')).toHaveCount(0);
  await page.locator('#entries li').click();
  await expect(page.locator('#entry-body blockquote')).toHaveText('scrapbook is a kind');
  await expect(page.locator('#entry-body h2')).toHaveText('On keeping things');
});

test('clips are cut into audio of their own, play in turn under a heading, and outlive the episode', async ({ page, device }) => {
  const feed = await device.follow(device.quiet); // on News, which downloads by itself and lets finished things go
  const [episode] = await device.entries({ feed });
  await expect.poll(() => downloads(device).length).toBe(1);
  await device.call('clip_keep', { key: episode.key, from: 2, to: 4, note: 'the first', headings: ['Quiet'] });
  await device.call('clip_keep', { key: episode.key, from: 9, to: 11.5, note: 'the second', headings: ['Quiet', 'Late'] });
  await device.call('clip_keep', { key: episode.key, from: 15, to: 17, note: 'not under it', headings: [] });
  // Behind the scenes each gets a file of its own.
  await expect.poll(async () => (await device.call('clips')).clips.filter((c) => c.own).length).toBe(3);
  expect(downloads(device).filter((f) => f.startsWith('clip-')).length).toBe(3);

  // The episode is finished and News lets it go; the clips stay and play.
  await device.call('done', { key: episode.key });
  await expect.poll(() => downloads(device).filter((f) => !f.startsWith('clip-'))).toEqual([]);

  await page.goto(device.url);
  await page.locator('#shelf-list .scrap').click();
  await expect(page.locator('#about .chip')).toHaveText(['Everything3', 'Late1', 'Quiet2', 'No heading1']);
  await page.locator('#about .chip', { hasText: 'Quiet' }).click();
  await expect(page.locator('#entries li .title')).toHaveText(['the second', 'the first']);
  await page.getByRole('button', { name: 'Play these 2' }).click();
  await expect(page.locator('#now-title')).toHaveText('the second');
  expect(await page.evaluate(() => document.getElementById('audio').src)).toMatch(/\/clip$/);
  // Its own audio is as long as the stretch was, to within a frame or two.
  await expect.poll(async () => (await playing(page)).length).toBeGreaterThan(2.4);
  expect((await playing(page)).length).toBeLessThan(2.65);
  // One after another, then round again.
  await expect(page.locator('#now-title')).toHaveText('the first', { timeout: 8000 });
  await expect(page.locator('#now-title')).toHaveText('the second', { timeout: 8000 });
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
  await page.locator('#about .chip', { hasText: 'No heading' }).click();
  await expect(page.locator('#entries li .title')).toHaveText(['not under it']);
  await expect(page.getByRole('button', { name: /^Play these/ })).toHaveCount(0);
});
