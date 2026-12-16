// Backup, import and export (SPEC.md §8.6).
import { test, expect } from './helpers.js';
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const CLI = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../../target/debug/foolscap');

const open = async (page) => {
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: 'Backup, import and export…' }).click();
  await expect(page.locator('.sheet h3')).toHaveText('Backup, import and export');
};

test('a backup is saved as a file, and holds what is yours', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  const [first] = await device.entries({ shelf: 'study' });
  await device.call('done', { key: first.key });
  await page.goto(device.url);
  await open(page);
  const [download] = await Promise.all([page.waitForEvent('download'), page.locator('#backup-save').click()]);
  expect(download.suggestedFilename()).toMatch(/^foolscap-backup-\d{4}-\d\d-\d\d\.json$/);
  const file = JSON.parse(readFileSync(await download.path(), 'utf8'));
  expect(file.kind).toBe('foolscap-backup');
  expect(file.ops.some((op) => op.body.op === 'set' && op.body.value === device.podcast)).toBe(true);
  expect(file.ops.some((op) => op.body.op === 'heard')).toBe(true);
  await expect(page.locator('#notice')).toContainText('Keep a copy somewhere other than this device');

  // Brought back in where it came from, it says so and changes nothing.
  await page.locator('#import-file').setInputFiles(await download.path());
  await expect(page.locator('#notice')).toHaveText('Everything in that backup was here already.');
});

test('a backup from another device is brought in beside what is here', async ({ page, device }) => {
  // Another device follows the blog on Keep and plays its Study shelf slowly.
  const other = path.join(device.dir, 'other');
  const file = path.join(device.dir, 'other.json');
  execFileSync(CLI, ['-C', other, 'add', device.blog, '--shelf', 'Keep']);
  execFileSync(CLI, ['-C', other, 'shelf', 'set', 'Study', 'speed', '0.6']);
  execFileSync(CLI, ['-C', other, 'backup', '-o', file]);

  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await open(page);
  await page.locator('#import-file').setInputFiles(file);
  // What it says is soon followed by what the fetch says, so what was done is what is checked.
  await expect.poll(async () => (await device.call('overview')).shelves.find((x) => x.id === 'keep').feeds.length).toBe(1);
  await expect(page.locator('dialog')).toBeHidden();
  // Both are followed now, each where its device put it, and the blog has been fetched.
  const { shelves } = await device.call('overview');
  const on = (id) => shelves.find((s) => s.id === id);
  expect(on('keep').feeds.map((f) => f.address)).toEqual([device.blog]);
  expect(on('study').feeds.map((f) => f.address)).toEqual([device.podcast]);
  expect(String(on('study').settings.speed)).toBe('0.6');
  await expect.poll(async () => (await device.entries({ shelf: 'keep' })).length).toBeGreaterThan(0);
});

test('feeds from another app come in by the same door, and go out as OPML', async ({ page, device }) => {
  await page.goto(device.url);
  await open(page);
  await expect(page.locator('#import .says')).toHaveText('From its OPML file. They go on News');
  await page.locator('#import-file').setInputFiles({
    name: 'pocketcasts.opml',
    mimeType: 'text/xml',
    buffer: Buffer.from(`<?xml version="1.0"?><opml version="2.0"><body><outline type="rss" text="Lessons" xmlUrl="${device.podcast}"/></body></opml>`),
  });
  await expect.poll(async () => (await device.call('overview')).shelves.find((s) => s.id === 'news').feeds.map((f) => f.address)).toEqual([device.podcast]);
  await expect(page.locator('dialog')).toBeHidden();
  await open(page);
  const [download] = await Promise.all([page.waitForEvent('download'), page.locator('#export').click()]);
  expect(download.suggestedFilename()).toBe('foolscap.opml');
  expect(readFileSync(await download.path(), 'utf8')).toContain(device.podcast.replace(/&/g, '&amp;'));
});

test('a file that is neither is refused in plain words, and nothing changes', async ({ page, device }) => {
  await page.goto(device.url);
  await open(page);
  await page.locator('#import-file').setInputFiles({ name: 'holiday.json', mimeType: 'application/json', buffer: Buffer.from('{"kind":"foolscap-backup","form":1,"made":0,"device":"abc","ops":[{"device":"abc","seq":1,"lamport":99999999999999999999,"wall":0,"body":{"op":"heard","entry":"x"}}]}') });
  await expect(page.locator('#notice')).toContainText(/not a Foolscap backup|did not write/);
  const { shelves } = await device.call('overview');
  expect(shelves.flatMap((s) => s.feeds)).toEqual([]);
});
