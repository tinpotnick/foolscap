// Finding things to follow: lists that people keep, and a name looked for
// in them (SPEC.md §6.1).
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test, expect, shortList, PHONE } from './helpers.js';

const openFollow = (page) => page.getByRole('button', { name: 'Follow…' }).click();
const row = (page, title) => page.locator('dialog li', { hasText: title });
const listRow = (page, title) => page.locator('dialog li .what.list', { hasText: title });

test('the open index leads to a list, and a feed is followed from it onto a chosen shelf', async ({ page, device }) => {
  await page.goto(device.url);
  await openFollow(page);
  // Nothing is followed yet, so lists are explained and the index offered.
  await expect(page.locator('dialog')).toContainText('A list is someone\'s own choice of feeds');
  await page.getByRole('button', { name: /The open index/ }).click();
  await expect(page.locator('dialog h3')).toHaveText('The open index');
  await expect(page.locator('dialog .note').first()).toContainText('A list kept by People who use Foolscap, at 127.0.0.1');
  await expect(page.locator('dialog li.under')).toHaveText(['By subject']);

  // It points to another list by a path alone.
  await page.getByRole('button', { name: /Short lists/ }).click();
  await expect(page.locator('dialog h3')).toHaveText('Short lists');
  await expect(page.locator('dialog .note').first()).toContainText('Nothing is followed from it unless you say so.');
  await expect(page.locator('dialog li .title')).toHaveText(['Arabic in Ten Minutes', 'A Small Blog']);
  await expect(row(page, 'Arabic in Ten Minutes').locator('.meta')).toHaveText('Short lessons for the bus.');
  // Opening a list follows nothing.
  await expect(page.locator('#shelf-list .feed')).toHaveCount(0);

  await page.getByLabel('Put them on').selectOption({ label: 'Study' });
  await page.getByRole('button', { name: 'Follow Arabic in Ten Minutes' }).click();
  await expect(row(page, 'Arabic in Ten Minutes').locator('.act')).toHaveText('On Study');
  await expect(page.locator('#shelf-list .feed')).toHaveText(['Arabic in Ten Minutes']);
  await expect(row(page, 'A Small Blog').getByRole('button')).toHaveText('Follow');

  // Back is the list it came from.
  await page.getByRole('button', { name: 'Back' }).click();
  await expect(page.locator('dialog h3')).toHaveText('The open index');

  // Following the list itself puts it among yours.
  await page.getByRole('button', { name: 'Follow this list' }).click();
  await expect(page.locator('#notice')).toContainText('Following the list The open index');
  await expect(page.getByRole('button', { name: 'Stop following this list' })).toBeVisible();
  await page.getByRole('button', { name: 'Back' }).click();
  await expect(page.locator('dialog h4')).toContainText(['Your lists']);
  await expect(page.locator('dialog li .what.list .title')).toHaveText(['The open index', 'Follow a list by its address']);
});

test('a followed list shows what its keeper added and dropped, until it has been looked at', async ({ page, device }) => {
  await device.call('list_follow', { address: device.short });
  // The keeper adds one and drops one, a moment later: what a list held
  // when it was first fetched is not news, and times are kept in seconds.
  await page.waitForTimeout(1100);
  writeFileSync(path.join(device.extra, 'short.opml'), shortList(device.url, ['podcast', 'news']));
  await device.call('list_open', { address: device.short, again: true });

  await page.goto(device.url);
  await openFollow(page);
  await expect(page.locator('dialog h4')).toHaveText(['New in lists you follow', 'Your lists']);
  await expect(row(page, 'The Long Field').locator('.meta')).toHaveText('added to Short lists · Slow news.');
  await expect(listRow(page, 'Short lists').locator('.count')).toHaveText('1 new');

  await page.getByRole('button', { name: /Short lists/ }).click();
  await expect(page.locator('dialog li .title')).toHaveText(['Arabic in Ten Minutes', 'The Long Field', 'A Small Blog']);
  await expect(row(page, 'The Long Field').locator('.meta')).toHaveText('Added · Slow news.');
  await expect(row(page, 'A Small Blog').locator('.meta')).toHaveText('Dropped from the list');
  await expect(page.locator('dialog li.under')).toHaveText(['No longer on the list']);

  // Seen once, it is not news the next time.
  await page.getByRole('button', { name: 'Back' }).click();
  await expect(page.locator('dialog h4')).toHaveText(['Your lists']);
  await expect(listRow(page, 'Short lists').locator('.count')).toHaveCount(0);

  // Stopping leaves what was followed from it alone.
  await page.getByRole('button', { name: /Short lists/ }).click();
  await page.getByRole('button', { name: 'Follow Arabic in Ten Minutes' }).click();
  await expect(row(page, 'Arabic in Ten Minutes').locator('.act')).toHaveText('On News');
  await page.getByRole('button', { name: 'Stop following this list' }).click();
  await expect(page.locator('#notice')).toContainText('What you followed from it stays.');
  await expect(page.locator('#shelf-list .feed')).toContainText(['Arabic in Ten Minutes']);
  expect((await device.call('lists')).lists).toEqual([]);
});

test('a name is looked for in the lists kept on the device, and nobody is asked', async ({ page, device }) => {
  // The list was opened once, so it is kept here.
  await device.call('list_open', { address: device.short });
  await device.follow(device.blog, 'keep');
  await page.goto(device.url);
  await openFollow(page);
  const box = page.getByLabel('Its address');
  const go = page.locator('dialog .buttons .primary');
  await expect(go).toHaveText('Follow');
  await box.fill('arabic ten');
  await expect(go).toHaveText('Look for it');
  await go.click();
  await expect(page.locator('dialog .found h4')).toHaveText('In your lists · nobody was asked');
  await expect(page.locator('dialog .found li .title')).toHaveText(['Arabic in Ten Minutes']);
  await expect(page.locator('dialog .found li .meta')).toHaveText('in Short lists · Short lessons for the bus.');
  await page.locator('dialog .found').getByRole('button', { name: 'Follow Arabic in Ten Minutes' }).click();
  await expect(page.locator('dialog .found li .act')).toHaveText('On News');

  // What is followed already is said to be, and is a press away.
  await box.fill('small');
  await go.click();
  await expect(page.locator('dialog .found li .meta')).toHaveText('You follow it, on Keep');

  // Not there: plain words, and what to do instead.
  await box.fill('gardening');
  await go.click();
  await expect(page.locator('dialog .found h4')).toHaveText('Not in your lists');
  await expect(page.locator('dialog .found .note')).toContainText('Type the address of its site instead');

  // An address is still followed as before.
  await box.fill(device.news);
  await expect(go).toHaveText('Follow');
  await go.click();
  await expect(page.locator('#list-heading')).toHaveText('The Long Field');
});

test('a list is followed by its address, and one that is not a list is refused in plain words', async ({ page, device }) => {
  await page.setViewportSize(PHONE);
  await page.goto(device.url);
  await page.getByRole('button', { name: 'Follow something' }).click();
  await page.getByRole('button', { name: 'Follow a list by its address' }).click();
  await page.getByLabel('The list\'s address').fill(device.podcast);
  await page.getByRole('button', { name: 'Open it' }).click();
  await expect(page.locator('dialog h3')).toHaveText('That list could not be opened');
  await expect(page.locator('dialog .problem')).toHaveText('That address does not hold a list of feeds.');
  await page.getByRole('button', { name: 'Back' }).click();

  await page.getByRole('button', { name: 'Follow a list by its address' }).click();
  await page.getByLabel('The list\'s address').fill(device.short);
  await page.getByRole('button', { name: 'Open it' }).click();
  await expect(page.locator('dialog h3')).toHaveText('Short lists');
  // On a phone the list fits the screen, with nothing off its side.
  const fits = await page.locator('dialog').evaluate((d) => d.scrollWidth <= d.clientWidth && d.getBoundingClientRect().right <= window.innerWidth);
  expect(fits).toBe(true);
  await page.getByRole('button', { name: 'Follow this list' }).click();
  await expect(page.getByRole('button', { name: 'Stop following this list' })).toBeVisible();
  expect((await device.call('lists')).lists.map((l) => l.title)).toEqual(['Short lists']);
});

test('a shelf is shared as a list, which someone else can then follow', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await device.follow(device.blog, 'news');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await page.getByRole('button', { name: 'Shelf settings' }).click();
  await page.getByRole('button', { name: 'Share as a list…' }).click();
  await expect(page.locator('dialog h3')).toHaveText('Share Study as a list');
  await expect(page.locator('dialog .note').first()).toContainText('one small file naming the feed on this shelf');
  await page.getByLabel('Called').fill('Arabic for learners');
  await page.getByLabel('Kept by').fill('Ada');
  const saving = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Save the list as a file' }).click();
  const saved = await saving;
  expect(saved.suggestedFilename()).toBe('arabic-for-learners.opml');
  await expect(page.locator('#notice')).toContainText('Saved a list of one feed');

  // Put where it has an address, it is a list like any other: only that
  // shelf is on it, with what the feed says of itself.
  writeFileSync(path.join(device.extra, 'mine.opml'), readFileSync(await saved.path()));
  const list = await device.call('list_open', { address: `${device.url}extra/mine.opml` });
  expect([list.title, list.keeper]).toEqual(['Arabic for learners', 'Ada']);
  expect(list.names.map((n) => [n.title, n.about, n.followed])).toEqual([['Arabic in Ten Minutes', 'Short lessons for the bus.', 'Study']]);
});
