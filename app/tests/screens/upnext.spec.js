// Up next: a line of your own, across shelves (SPEC.md §4.1).
import { test, expect, playing, more } from './helpers.js';

const row = (page, title) => page.locator('#entries li', { hasText: title });
const lined = async (device) => (await device.call('line')).entries.map((e) => e.title.split(':')[0]);
const nearEnd = (page) => page.evaluate(() => { document.getElementById('audio').currentTime = 19; });

test('things are lined up from a page or a row, put in order, and play one after another across shelves', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep'); // Keep stops when one ends
  await device.call('shelf_set', { shelf: 'keep', setting: 'show', value: 'list' }); // one list: by feed has a test of its own
  await device.follow(device.quiet, 'news');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();

  // From an entry's page.
  await row(page, 'Lesson 2').click();
  await more(page, 'Play last');
  await expect(row(page, 'Lesson 2').locator('.meta b', { hasText: 'up next' })).toBeVisible();
  // From a row, with the right mouse button.
  await row(page, 'Lesson 3').click({ button: 'right' });
  await expect(page.locator('#row-menu button')).toHaveText(['Play now', 'Play next', 'Play last']);
  await page.locator('#row-menu').getByRole('button', { name: 'Play last' }).click();
  await expect(page.locator('#row-menu')).toBeHidden();
  // And from another shelf, to the front.
  await page.locator('#shelf-list .shelf', { hasText: 'News' }).click();
  await row(page, 'An hour of quiet').click({ button: 'right' });
  await page.locator('#row-menu').getByRole('button', { name: 'Play next' }).click();
  await expect.poll(() => lined(device)).toEqual(['An hour of quiet', 'Lesson 2', 'Lesson 3']);

  // Something else is played by hand: the line waits behind it.
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await row(page, 'Lesson 1').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await expect(page.getByRole('button', { name: 'Up next · 3' })).toBeVisible();

  // The line opens to be put in order.
  await page.getByRole('button', { name: 'Up next · 3' }).click();
  const sheet = page.locator('dialog .line');
  await expect(sheet.locator('li .title')).toHaveText(['An hour of quiet', 'Lesson 2: Greetings', 'Lesson 3: At the market']);
  await expect(sheet).toContainText('After these, Keep carries on as it would.');
  await expect(sheet.getByRole('button', { name: 'Move An hour of quiet up' })).toBeDisabled();
  await sheet.getByRole('button', { name: 'Move Lesson 3: At the market up' }).click();
  await expect(sheet.locator('li .title')).toHaveText(['An hour of quiet', 'Lesson 3: At the market', 'Lesson 2: Greetings']);
  await sheet.getByRole('button', { name: 'Take An hour of quiet out' }).click();
  await expect(sheet.locator('li .title')).toHaveText(['Lesson 3: At the market', 'Lesson 2: Greetings']);
  await sheet.getByRole('button', { name: 'Done' }).click();
  await expect.poll(() => lined(device)).toEqual(['Lesson 3', 'Lesson 2']);

  // Lesson 1 ends. Keep by itself would stop; the line goes on, in its order.
  await nearEnd(page);
  await expect(page.locator('#now-title')).toHaveText('Lesson 3: At the market', { timeout: 8000 });
  await expect.poll(() => lined(device)).toEqual(['Lesson 2']);
  await expect(page.getByRole('button', { name: 'Up next · 1' })).toBeVisible();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await nearEnd(page);
  await expect(page.locator('#now-title')).toHaveText('Lesson 2: Greetings', { timeout: 8000 });
  await expect.poll(() => lined(device)).toEqual([]);
  // With the line empty the shelf's own rule is back: Keep stops.
  await expect(page.getByRole('button', { name: /^Up next/ })).toBeHidden();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await nearEnd(page);
  await expect.poll(async () => (await playing(page)).paused, { timeout: 8000 }).toBe(true);
  await expect(page.locator('#now-title')).toHaveText('Lesson 2: Greetings');
});

test('the line beats a shelf that plays things again, is brought onto the device, and can be played from or cleared', async ({ page, device }) => {
  await device.follow(device.podcast, 'study'); // Study plays the same one again
  const quiet = await device.follow(device.quiet, 'keep'); // Keep downloads nothing by itself
  const [hour] = await device.entries({ feed: quiet });
  expect(hour.downloaded).toBe(false);
  await device.call('line_last', { key: hour.key });
  // What is lined up is wanted here.
  await expect.poll(async () => (await device.entries({ feed: quiet }))[0].downloaded).toBe(true);

  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await row(page, 'Lesson 1').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await nearEnd(page);
  await expect(page.locator('#now-title')).toHaveText('An hour of quiet', { timeout: 10000 });

  // An entry in the line says so in its menu, and can be taken out there.
  await row(page, 'Lesson 3').click();
  await more(page, 'Play next');
  await row(page, 'Lesson 2').click();
  await more(page, 'Play next');
  await expect.poll(() => lined(device)).toEqual(['Lesson 2', 'Lesson 3']);
  await more(page, 'Take out of up next');
  await expect.poll(() => lined(device)).toEqual(['Lesson 3']);

  // Played straight from the line, it leaves it.
  await page.getByRole('button', { name: 'Up next · 1' }).click();
  await page.locator('dialog').getByRole('button', { name: 'Play Lesson 3: At the market now' }).click();
  await expect(page.locator('#now-title')).toHaveText('Lesson 3: At the market');
  await expect.poll(() => lined(device)).toEqual([]);

  // Cleared in one press.
  await device.call('line_last', { key: hour.key });
  await page.reload();
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await row(page, 'Lesson 1').getByRole('button', { name: /^Play/ }).click();
  await page.getByRole('button', { name: 'Up next · 1' }).click();
  await page.locator('dialog').getByRole('button', { name: 'Clear' }).click();
  await expect(page.locator('dialog')).toContainText('Nothing is lined up.');
  await expect.poll(() => lined(device)).toEqual([]);
});
