// Feeds that carry only the opening of each article.
import { rmSync } from 'node:fs';
import path from 'node:path';
import { test, expect, more, offered } from './helpers.js';

test('the whole of an article can be fetched from its site, and the feed gone back to', async ({ page, device }) => {
  await device.follow(device.news, 'keep');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.locator('#entries').getByText('The canal that froze').click();
  await expect(page.locator('.words')).toHaveText('The opening of the canal that froze. Read more on our site.');

  await more(page, 'Get the whole article');
  await expect(page.locator('.words')).toContainText('The last line of canal, which the feed never carried.');
  await expect(page.locator('.words')).toContainText('Paragraph 3 about the canal that froze');
  // The site's menus and adverts are left behind, and nothing of the page can act.
  for (const junk of ['Donate today', 'Subscribe now', 'Cookies']) await expect(page.locator('.words')).not.toContainText(junk);
  expect(await page.evaluate(() => window.stolen)).toBeUndefined();
  await expect(page.locator('.words script')).toHaveCount(0);
  // Its pictures are held back like any others.
  await expect(page.locator('.pictures')).toContainText('One picture not loaded');
  await expect(page.locator('#entry-body .state')).toContainText('Whole article, fetched from its site');
  expect(await offered(page)).not.toContain('Get the whole article');

  // It is kept: the site can go and it still reads whole.
  rmSync(path.join(device.extra, 'canal.html'));
  await page.reload();
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.locator('#entries').getByText('The canal that froze').click();
  await expect(page.locator('.words')).toContainText('The last line of canal');

  await more(page, 'Show what the feed gave');
  await expect(page.locator('.words')).toHaveText('The opening of the canal that froze. Read more on our site.');
});

test('a page with no article in it is said so in plain words', async ({ page, device }) => {
  await device.follow(device.news, 'keep');
  await device.call('shelf_set', { shelf: 'keep', setting: 'show', value: 'list' }); // one list: by feed has a test of its own
  rmSync(path.join(device.extra, 'ferry.html'));
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.locator('#entries').getByText('The ferry that ran on time').click();
  await more(page, 'Get the whole article');
  await expect(page.locator('#notice')).toHaveText('Nothing is at that address any more.');
  await expect(page.locator('.words')).toContainText('The opening of the ferry');
  // It can be asked for again.
  expect(await offered(page)).toContain('Get the whole article');
});

test('a feed set to whole articles brings them by itself, ready for when there is no connection', async ({ page, device }) => {
  const feed = await device.follow(device.news);
  await page.goto(device.url);
  await page.locator('#shelf-list .feed').click();
  await expect(page.locator('#list-heading')).toHaveText('The Long Field');
  await page.getByLabel('Articles', { exact: true }).selectOption({ label: 'Articles whole, from the site' });
  // The new stories come; the one from the feed's history does not.
  await expect.poll(async () => (await device.entries({ feed })).filter((e) => e.whole).map((e) => e.title).sort())
    .toEqual(['Notes from the fish market', 'The canal that froze', 'The ferry that ran on time']);

  // The site goes away. Nothing was opened beforehand; it reads whole all the same.
  for (const slug of ['canal', 'ferry', 'market', 'bridge']) rmSync(path.join(device.extra, `${slug}.html`));
  await page.locator('#entries').getByText('The ferry that ran on time').click();
  await expect(page.locator('.words')).toContainText('The last line of ferry, which the feed never carried.');
  // Set for the feed, so there is no going back one article at a time.
  await expect(page.getByRole('button', { name: 'Show what the feed gave' })).toHaveCount(0);
  await expect(page.getByLabel('Articles', { exact: true })).toHaveValue('whole');
});
