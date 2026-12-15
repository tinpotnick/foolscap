// Downloads, and looking for new things without being asked.
import { rmSync, writeFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { test, expect, playing, podcast, more, offered } from './helpers.js';

const downloads = (device) => readdirSync(path.join(device.dir, 'store', 'downloads'));

test('a shelf downloads the next few by itself, and they play with the site gone', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  // Study keeps the next three lessons on the device. Nothing was pressed.
  await expect(page.locator('#entries .held')).toHaveCount(3);
  expect(downloads(device).length).toBe(3);

  // The site goes away. The lesson still plays, from this device.
  rmSync(path.join(device.extra, 'tone.wav'));
  await page.getByRole('button', { name: /^Play Lesson 1/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  expect(await page.evaluate(() => document.getElementById('audio').currentSrc)).not.toContain('/extra/');
  // And can be moved about in, as a file from the site can.
  await page.evaluate(() => { document.getElementById('audio').currentTime = 12; });
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(12.2);
});

test('where a shelf downloads only when asked, a download is asked for and removed by hand', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep');
  await device.call('shelf_set', { shelf: 'keep', setting: 'show', value: 'list' }); // one list: by feed has a test of its own
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.waitForTimeout(600);
  await expect(page.locator('#entries .held')).toHaveCount(0);
  expect(downloads(device)).toEqual([]);

  await page.locator('#entries').getByText('Lesson 2: Greetings').click();
  await more(page, 'Download');
  await expect(page.locator('#entry-body .state')).toContainText('On this device');
  await expect(page.locator('#entries li', { hasText: 'Lesson 2' }).getByLabel('On this device')).toBeVisible();
  expect(downloads(device).length).toBe(1);

  await more(page, 'Remove download');
  await expect(page.locator('#entry-body .state')).toHaveCount(0);
  expect(await offered(page)).toContain('Download');
  await expect(page.locator('#entries .held')).toHaveCount(0);
  expect(downloads(device)).toEqual([]);
});

test('on News a download goes once it has been heard', async ({ page, device }) => {
  await device.follow(device.podcast);
  await page.goto(device.url);
  await expect(page.locator('#entries .held')).toHaveCount(3);
  const [newest] = await device.entries({ shelf: 'news' });
  await device.call('done', { key: newest.key });
  await expect.poll(() => downloads(device).length).toBe(2);
  await page.getByRole('button', { name: 'Show older and finished' }).click();
  await expect(page.locator('#entries .held')).toHaveCount(2);
});

test('with no room, nothing is downloaded and the entry says why', async ({ page, device }) => {
  await device.call('device_set', { setting: 'download-space', value: '0' });
  await device.follow(device.podcast, 'keep');
  await device.call('shelf_set', { shelf: 'keep', setting: 'show', value: 'list' }); // one list: by feed has a test of its own
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.locator('#entries').getByText('Lesson 2: Greetings').click();
  await more(page, 'Download');
  await expect(page.locator('#entry-body .state')).toContainText('No room to download');
  expect(downloads(device)).toEqual([]);

  // Room is made in this device's settings, and it arrives.
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: 'Fetching and downloads…' }).click();
  await expect(page.locator('#held')).toHaveText('Nothing is downloaded yet.');
  await page.getByLabel('Room for downloads, GB').fill('2');
  await page.getByLabel('Room for downloads, GB').blur();
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.locator('#entry-body .state')).toContainText('On this device');
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: 'Fetching and downloads…' }).click();
  await expect(page.locator('#held')).toHaveText('One download on this device, taking 1 MB.');
});

test('new things arrive by themselves while the app is open', async ({ page, device }) => {
  await device.follow(device.podcast);
  await page.goto(device.url);
  await expect(page.locator('#entries .title')).toHaveCount(3);
  // The podcast publishes another. Set to look often, the app finds it,
  // shows it and downloads it, with nothing pressed.
  writeFileSync(path.join(device.extra, 'podcast.xml'), podcast(device.url, [4]));
  await device.call('device_set', { setting: 'fetch-every', value: '0.01' });
  await expect(page.locator('#entries .title').first()).toHaveText('Lesson 4: Something new');
  await expect(page.locator('#shelf-list .shelf .count').first()).toHaveText('4');
  await expect(page.locator('#entries li', { hasText: 'Lesson 4' }).getByLabel('On this device')).toBeVisible();
});

test('reading is not disturbed when something arrives behind the scenes', async ({ page, device }) => {
  // News set to bring nothing by itself, so the article asks about its picture.
  await device.call('shelf_set', { shelf: 'news', setting: 'download', value: 'when-asked' });
  await device.follow(device.blog);
  await device.follow(device.podcast, 'keep');
  await page.setViewportSize({ width: 1280, height: 300 });
  await page.goto(device.url);
  await page.getByText('On keeping things').click();
  await page.getByRole('button', { name: 'Show it' }).click();
  await page.locator('#entry').evaluate((el) => { el.scrollTop = 60; });
  // A download is asked for elsewhere and arrives; every screen is drawn again.
  const [lesson] = await device.entries({ shelf: 'keep' });
  await device.call('download', { key: lesson.key });
  await expect.poll(() => downloads(device).length).toBe(1);
  await page.waitForTimeout(2000);
  expect(await page.locator('#entry').evaluate((el) => el.scrollTop)).toBe(60);
  await expect(page.locator('.words img')).toBeVisible();
});

test('an article can be downloaded, and then its pictures come from this device', async ({ page, device }) => {
  // On Keep, where what is read stays in the list.
  await device.follow(device.blog, 'keep');
  const asked = [];
  page.on('request', (r) => { if (r.url().includes('/extra/pixel.png')) asked.push(r.url()); });
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.getByText('On keeping things').click();
  await expect(page.locator('.pictures')).toContainText('One picture not loaded');
  await more(page, 'Download');
  await expect(page.locator('#entry-body .state')).toContainText('On this device');
  // The picture shows without being asked about, and without the page asking its site.
  await expect(page.locator('.words img')).toBeVisible();
  await expect(page.locator('.pictures')).toHaveCount(0);
  expect(await page.locator('.words img').getAttribute('src')).not.toContain('/extra/');
  expect(await page.locator('.words img').evaluate((img) => img.decode().then(() => img.naturalWidth))).toBeGreaterThan(0);
  expect(asked).toEqual([]);
  await expect(page.locator('#entries li', { hasText: 'On keeping things' }).getByLabel('On this device')).toBeVisible();

  // The site goes away; the article is whole all the same.
  rmSync(path.join(device.extra, 'pixel.png'));
  await page.reload();
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.locator('#entries').getByText('On keeping things').click();
  await expect(page.locator('.words img')).toBeVisible();
  expect(await page.locator('.words img').evaluate((img) => img.decode().then(() => img.naturalWidth))).toBeGreaterThan(0);

  // Removed by hand: the files go and it asks again.
  await more(page, 'Remove download');
  await expect(page.locator('.pictures')).toBeVisible();
  expect(downloads(device)).toEqual([]);
});

test('something pinned stays at the top, stays when finished, and is downloaded', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep');
  await device.call('shelf_set', { shelf: 'keep', setting: 'show', value: 'list' }); // one list: by feed has a test of its own
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await expect(page.locator('#entries .title').first()).toHaveText('Lesson 3: At the market');
  await page.locator('#entries').getByText('Lesson 1: The alphabet').click();
  await page.getByRole('button', { name: 'Pin', exact: true }).click();
  await expect(page.locator('#entries .title').first()).toHaveText('Lesson 1: The alphabet');
  await expect(page.locator('#entries li').first().getByLabel('Pinned')).toBeVisible();
  // Keep downloads only when asked; pinning is asking.
  await expect(page.locator('#entries li').first().getByLabel('On this device')).toBeVisible();
  expect(downloads(device).length).toBe(1);

  // On News, where finished things go, a pinned one stays.
  await page.locator('#entry-more').click();
  await page.getByLabel('Keep on a shelf').selectOption({ label: 'News' });
  await more(page, 'Mark as finished');
  await page.locator('#shelf-list .shelf', { hasText: 'News' }).click();
  await expect(page.locator('#entries .title')).toHaveText(['Lesson 1: The alphabet']);
  await page.waitForTimeout(700);
  expect(downloads(device).length).toBe(1);

  // Unpinned, it goes the way of the shelf, and so does its download.
  await page.locator('#entries').getByText('Lesson 1: The alphabet').click();
  await page.getByRole('button', { name: 'Unpin' }).click();
  await expect(page.locator('#entries .title')).toHaveCount(0);
  await expect.poll(() => downloads(device).length).toBe(0);
});

test('a shelf that downloads brings articles whole, pictures and all, with nothing pressed', async ({ page, device }) => {
  // News brings the next three of each feed by itself.
  await device.follow(device.blog);
  const feed = await device.follow(device.news);
  const asked = [];
  page.on('request', (r) => { if (r.url().includes('/extra/pixel.png')) asked.push(r.url()); });
  await page.goto(device.url);
  await expect.poll(async () => (await device.entries({ feed })).filter((e) => e.downloaded && e.whole).length).toBe(3);

  // The site goes away before anything was opened.
  for (const file of ['pixel.png', 'canal.html', 'ferry.html', 'market.html']) rmSync(path.join(device.extra, file));

  // A blog post: its picture is there, with no asking and no word to its site.
  await page.locator('#entries').getByText('On keeping things').click();
  await expect(page.locator('#entry-body .state')).toContainText('On this device');
  await expect(page.locator('.words img')).toBeVisible();
  await expect(page.locator('.pictures')).toHaveCount(0);
  expect(await page.locator('.words img').evaluate((img) => img.decode().then(() => img.naturalWidth))).toBeGreaterThan(0);

  // A news story whose feed gave one line: the whole of it, and its picture.
  await page.locator('#entries').getByText('The canal that froze').click();
  await expect(page.locator('.words')).toContainText('The last line of canal, which the feed never carried.');
  await expect(page.locator('.words img')).toBeVisible();
  await expect(page.locator('.pictures')).toHaveCount(0);
  expect(asked).toEqual([]);

  // Opening it finished it, and News lets finished things go. It is not
  // taken away from under the reader.
  await page.waitForTimeout(700);
  await page.locator('#entries').getByText('The ferry that ran on time').click();
  await page.getByRole('button', { name: 'Show older and finished' }).click();
  await page.locator('#entries').getByText('The canal that froze').click();
  await expect(page.locator('.words img')).toBeVisible();
  await expect(page.locator('.pictures')).toHaveCount(0);
});

test('an article with no pictures downloads as all here', async ({ page, device }) => {
  await device.call('shelf_set', { shelf: 'news', setting: 'download', value: 'when-asked' });
  await device.follow(device.blog);
  await page.goto(device.url);
  await page.locator('#entries').getByText('First post').click();
  await more(page, 'Download');
  await expect(page.locator('#entry-body .state')).toContainText('On this device');
});

test('on mobile data the shelf\'s downloads wait for wi-fi, and the device\'s settings say so', async ({ page, device }) => {
  // A computer does not say what its connection is: there is no such setting.
  await page.goto(device.url);
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: 'Fetching and downloads…' }).click();
  await expect(page.getByLabel('Look for new things')).toHaveValue('1440');
  await expect(page.getByLabel('Downloads on mobile data')).toHaveCount(0);
  await page.getByRole('button', { name: 'Done' }).click();

  // A phone does. On mobile data, Study's three do not come.
  await device.call('connection', { metered: true });
  await device.follow(device.podcast, 'study');
  await page.reload();
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await expect(page.locator('#entries li').first()).toBeVisible();
  await expect.poll(async () => (await device.call('status')).forWifi).toBe(true);
  expect(downloads(device)).toEqual([]);
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: 'Fetching and downloads…' }).click();
  await expect(page.locator('#mobile')).toContainText('waiting for wi-fi');

  // Let through in this device's settings, they arrive.
  await page.getByLabel('Downloads on mobile data').selectOption({ label: 'download anyway' });
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.locator('#entries .held')).toHaveCount(3);
});
