// Shelves, following, and what the rules do to the list.
import { test, expect, more, WIDE, PHONE } from './helpers.js';

test('a new store has three shelves and says what to do', async ({ page, device }) => {
  await page.goto(device.url);
  await expect(page.locator('#shelf-list .shelf')).toHaveText(['News', 'Keep', 'Study']);
  await expect(page.locator('#entries')).toContainText('Nothing is followed yet');
});

test('following a podcast from its address puts it on the chosen shelf', async ({ page, device }) => {
  await page.goto(device.url);
  await page.getByRole('button', { name: 'Discover' }).click();
  await page.getByLabel('A name or an address').fill(device.podcast);
  await page.getByRole('radio', { name: 'Study' }).click();
  await page.getByRole('button', { name: 'Follow', exact: true }).click();
  await expect(page.locator('#list-heading')).toHaveText('Arabic in Ten Minutes');
  // Study: oldest first, the whole history on show.
  await expect(page.locator('#entries .title')).toHaveText(['Lesson 1: The alphabet', 'Lesson 2: Greetings', 'Lesson 3: At the market']);
  await expect(page.locator('#shelf-list .feed')).toHaveText(['Arabic in Ten Minutes']);
});

test('an address with nothing behind it is refused in plain words', async ({ page, device }) => {
  await page.goto(device.url);
  await page.getByRole('button', { name: 'Discover' }).click();
  await page.getByLabel('A name or an address').fill(`${device.url}extra/nothing-here`);
  await page.getByRole('button', { name: 'Follow', exact: true }).click();
  await expect(page.locator('.way .problem')).toHaveText('Nothing is at that address any more.');
  // What was typed is still there to be put right.
  await expect(page.getByLabel('A name or an address')).toHaveValue(`${device.url}extra/nothing-here`);
});

test('on News only the newest few are new, and the rest are a press away', async ({ page, device }) => {
  await device.follow(device.blog);
  await page.goto(device.url);
  await expect(page.locator('#entries .title')).toHaveText(['On keeping things', 'لماذا نتعلم العربية', 'First post']);
  await expect(page.locator('#shelf-list .shelf .count')).toHaveText('3');
  await page.getByRole('button', { name: 'Show older and finished' }).click();
  await expect(page.locator('#entries .title')).toHaveCount(4);
});

test('reading an article on News finishes it, and its words are made safe', async ({ page, device }) => {
  await device.follow(device.blog);
  await page.goto(device.url);
  await page.evaluate(() => { window.opened = []; window.open = (a) => window.opened.push(a); });
  await page.getByText('On keeping things').click();
  await expect(page.locator('#entry-body h2')).toHaveText('On keeping things');
  await expect(page.locator('.words')).toContainText('A scrapbook is a kind of memory.');
  await expect(page.locator('#entry-body .heard')).toContainText('Read once, last today');
  await expect(page.locator('#shelf-list .shelf .count')).toHaveText('2');
  // Still in the list, greyed, until the list is next loaded.
  await expect(page.locator('#entries li.done .title')).toHaveText('On keeping things');
  // Nothing in the feed's HTML ran, and its links leave by the front door.
  await page.locator('.words p').first().click();
  await page.locator('.words a').click();
  expect(await page.evaluate(() => window.stolen)).toBeUndefined();
  expect(await page.evaluate(() => window.opened)).toEqual([`${device.url}extra/elsewhere`]);
  await expect(page.locator('.words script, .words [onclick], .words [onerror]')).toHaveCount(0);
  // Found in use: read again, it stayed at once. Another is opened, and
  // then this one a second time and a third.
  for (const said of ['Read twice', 'Read 3 times']) {
    await page.getByText('First post').click();
    await expect(page.locator('#entry-body h2')).toHaveText('First post');
    await page.locator('#entries').getByText('On keeping things').click();
    await expect(page.locator('#entry-body .heard')).toContainText(said);
  }
  // Drawn again while it is open, nothing more is counted.
  await page.locator('#entries').getByText('On keeping things').click();
  await expect(page.locator('#entry-body h2')).toHaveText('On keeping things');
  await page.waitForTimeout(300);
  await expect(page.locator('#entry-body .heard')).toContainText('Read 3 times');
});

test('Arabic runs right to left', async ({ page, device }) => {
  await device.follow(device.blog);
  await page.goto(device.url);
  await page.getByText('لماذا نتعلم العربية').click();
  await expect(page.locator('#entry-body h2')).toHaveCSS('direction', 'rtl');
  await expect(page.locator('.words')).toHaveCSS('direction', 'rtl');
});

test('one entry can be kept on another shelf and put back', async ({ page, device }) => {
  await device.follow(device.podcast);
  await page.goto(device.url);
  await page.getByText('Lesson 2: Greetings').click();
  await page.locator('#entry-more').click();
  await page.getByLabel('Keep on a shelf').selectOption({ label: 'Study' });
  await expect(page.locator('#entry-body .on-shelf')).toHaveText('Study shelf');
  await expect(page.locator('#entries .title')).toHaveText(['Lesson 3: At the market', 'Lesson 1: The alphabet']);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await expect(page.locator('#entries .title')).toHaveText(['Lesson 2: Greetings']);
  await expect(page.locator('#entries .meta')).toContainText('kept');
  await page.locator('#entries').getByText('Lesson 2: Greetings').click();
  await page.locator('#entry-more').click();
  await page.getByLabel('Keep on a shelf').selectOption({ label: 'Put back with its feed' });
  await expect(page.locator('#entries')).toContainText('Nothing here yet.');
});

test('a shelf can be made, changed and removed, and refusals are shown', async ({ page, device }) => {
  await page.goto(device.url);
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: 'New shelf' }).click();
  await page.getByLabel('Its name').fill('Music');
  await page.getByRole('button', { name: 'Make it' }).click();
  await expect(page.locator('dialog h3')).toHaveText('How this shelf treats things');
  await page.getByLabel('When finished').selectOption({ label: 'it stays' });
  await page.locator('dialog').getByLabel('Speed').fill('1.25');
  await page.locator('dialog').getByLabel('Speed').blur();
  await page.locator('dialog').getByLabel('Name').fill('News');
  await page.locator('dialog').getByLabel('Name').blur();
  await expect(page.locator('dialog .problem')).toHaveText('There is already a shelf called "News".');
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.locator('#shelf-list .shelf')).toHaveText(['News', 'Keep', 'Study', 'Music']);
  const music = (await device.call('overview')).shelves.find((s) => s.name === 'Music');
  expect(music.settings).toMatchObject({ finished: 'stays', speed: 1.25 });

  // With a feed on it, it will not go; emptied, it does.
  const feed = await device.follow(device.podcast, music.id);
  await page.reload();
  await page.locator('#shelf-list .shelf', { hasText: 'Music' }).click();
  await page.getByRole('button', { name: 'Shelf settings' }).click();
  await page.getByRole('button', { name: 'Remove this shelf' }).click();
  await expect(page.locator('dialog .problem')).toHaveText('"Music" still has things on it; move them first.');
  await page.getByRole('button', { name: 'Done' }).click();
  await page.locator('#shelf-list .feed').click();
  await page.getByLabel('Shelf', { exact: true }).selectOption({ label: 'On Keep' });
  await expect(page.locator('#shelf-list button:not(.scrap):not(.discover)')).toHaveText(['News', 'Keep', 'Arabic in Ten Minutes', 'Study', 'Music']);
  expect((await device.call('overview')).shelves.find((s) => s.id === 'keep').feeds[0].id).toBe(feed);
});

test('stopping following asks first', async ({ page, device }) => {
  await device.follow(device.podcast);
  await page.goto(device.url);
  await page.locator('#shelf-list .feed').click();
  await page.getByRole('button', { name: 'Stop following' }).click();
  await expect(page.locator('dialog h3')).toHaveText('Stop following Arabic in Ten Minutes?');
  await page.locator('dialog').getByRole('button', { name: 'Stop following' }).click();
  await expect(page.locator('#shelf-list .feed')).toHaveCount(0);
});

test('in a narrow window there is one pane at a time, with a way back', async ({ page, device }) => {
  await device.follow(device.blog);
  await page.setViewportSize({ width: 400, height: 860 });
  await page.goto(device.url);
  await expect(page.locator('#home')).toBeVisible();
  await expect(page.locator('#list')).toBeHidden();
  await page.locator('#home .bar', { hasText: 'News' }).click();
  await expect(page.locator('#list')).toBeVisible();
  await expect(page.locator('#home')).toBeHidden();
  await page.getByText('First post').click();
  await expect(page.locator('#entry')).toBeVisible();
  await page.getByRole('button', { name: 'Back' }).click();
  await expect(page.locator('#list')).toBeVisible();
  await page.getByRole('button', { name: 'Shelves' }).click();
  await expect(page.locator('#home')).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
});

test('on a phone the first screen is trays of covers, each with its shelf as a coloured lip, and a side menu as the other way in', async ({ page, device }) => {
  await device.follow(device.blog);
  const podcast = await device.follow(device.podcast, 'study');
  await page.setViewportSize({ width: 390, height: 800 });
  await page.goto(device.url);
  // The masthead says the day and what is waiting in all.
  await expect(page.locator('#home-edition')).toHaveText(/^\w+day edition · 3 waiting$/);
  // At a glance: each shelf, with a number where the shelf counts what is new.
  await expect(page.locator('.glance button')).toHaveText(['News3', 'Keep', 'Study']);
  // Each shelf is a tray with its lip beneath; then the scrapbook, and Discover.
  const bars = page.locator('#home .bar');
  await expect(bars.locator('b')).toHaveText(['News', 'Keep', 'Study', 'Scrapbook', 'Discover']);
  await expect(bars.nth(0)).toContainText('1 feed · 3 waiting');
  await expect(bars.nth(1)).toContainText('Nothing on this shelf yet');
  await expect(bars.nth(2)).toContainText('1 feed'); // Study does not count what is new
  await expect(page.getByRole('button', { name: /, 3 waiting$/ })).toHaveCount(1);
  const bar = await bars.first().boundingBox();
  expect(bar.width).toBeGreaterThan(340);
  expect(bar.height).toBeGreaterThanOrEqual(40);
  expect(bar.height).toBeLessThanOrEqual(52);
  // Covers are small tiles with their names, standing in the tray above the lip.
  const cover = page.getByRole('button', { name: 'Arabic in Ten Minutes', exact: true });
  const box = await cover.boundingBox();
  expect(box.width).toBeGreaterThanOrEqual(56);
  expect(box.width).toBeLessThan(80);
  await expect(cover.locator('.title')).toHaveText('Arabic in Ten Minutes');
  const study = await bars.nth(2).boundingBox();
  expect(study.y).toBeGreaterThan(box.y + box.height - 1);
  expect(study.y - (box.y + box.height)).toBeLessThan(24);
  // Under the lip, what is next on the shelf, in the shelf's own order.
  await expect(page.locator('#rack-study .next')).toHaveText(/^NextLesson 1: The alphabet/);
  await expect(page.locator('#rack-keep .next')).toHaveCount(0);
  // A shelf with more covers than fit scrolls sideways in its own tray;
  // the screen itself never goes off the side.
  await page.locator('#rack-news .covers').evaluate((c) => { for (let i = 0; i < 12; i++) c.append(c.firstElementChild.cloneNode(true)); });
  expect(await page.evaluate(() => document.querySelector('#home-shelves').scrollWidth <= window.innerWidth)).toBe(true);
  expect(await page.locator('#rack-news .covers').evaluate((c) => c.scrollWidth > c.clientWidth)).toBe(true);
  // Every tray has a place for another, which leads to Discover.
  await expect(page.locator('.cover.add')).toHaveCount(3);
  // The scrapbook and Discover are rows, not shelves.
  await expect(page.locator('#home .bar.plain b')).toHaveText(['Scrapbook', 'Discover']);
  await expect(page.locator('#shelves')).toBeHidden();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);

  // A cover goes straight to its feed.
  await cover.click();
  await expect(page.locator('#list-heading')).toHaveText('Arabic in Ten Minutes');
  await page.getByRole('button', { name: 'Shelves' }).click();

  // The side menu is the same list the desktop has, and closes when something is chosen.
  await page.getByRole('button', { name: 'Menu' }).click();
  await expect(page.locator('#shelves')).toBeVisible();
  await expect(page.locator('#shelf-list .shelf')).toHaveText([/News/, /Keep/, /Study/]);
  await page.locator('#shelf-list .feed', { hasText: 'Arabic in Ten Minutes' }).click();
  await expect(page.locator('#list-heading')).toHaveText('Arabic in Ten Minutes');
  await expect(page.locator('#shelves')).toBeHidden();
  await page.getByRole('button', { name: 'Shelves' }).click();
  // It also closes by pressing beside it, or Escape.
  await page.getByRole('button', { name: 'Menu' }).click();
  await expect(page.locator('#shelves')).toBeVisible();
  await page.mouse.click(375, 400);
  await expect(page.locator('#shelves')).toBeHidden();
  await page.getByRole('button', { name: 'Menu' }).click();
  await page.keyboard.press('Escape');
  await expect(page.locator('#shelves')).toBeHidden();
  // The phone's own way back goes one step out at a time: out of the
  // player, the entry, the list and the menu, and never past the first screen
  // while there is somewhere to go back to.
  await page.locator('#home .bar', { hasText: 'News' }).click();
  await page.getByText('First post').click();
  await expect(page.locator('#entry')).toBeVisible();
  await page.goBack();
  await expect(page.locator('#list')).toBeVisible();
  await page.goBack();
  await expect(page.locator('#home')).toBeVisible();
  await page.getByRole('button', { name: 'Menu' }).click();
  await expect(page.locator('#shelves')).toBeVisible();
  await page.goBack();
  await expect(page.locator('#shelves')).toBeHidden();
  await expect(page.locator('#home')).toBeVisible();
  // Chosen from the menu, a feed is one step in, not two.
  await page.getByRole('button', { name: 'Menu' }).click();
  await page.locator('#shelf-list .feed', { hasText: 'Arabic in Ten Minutes' }).click();
  await expect(page.locator('#list')).toBeVisible();
  await page.goBack();
  await expect(page.locator('#home')).toBeVisible();
  expect(await page.evaluate(() => history.state.deep)).toBe(0);
  // The Android app asks the page to step back, and is told when there is nowhere to go.
  expect(await page.evaluate(() => window.foolscapBack())).toBe(false);
  await page.locator('#home .bar', { hasText: 'News' }).click();
  await expect(page.locator('#list')).toBeVisible();
  expect(await page.evaluate(() => window.foolscapBack())).toBe(true);
  await expect(page.locator('#home')).toBeVisible();
  // Discover is a screen like a shelf's, not a box over the top.
  await page.locator('#home').getByRole('button', { name: 'Discover' }).first().click();
  await expect(page.locator('#list-heading')).toHaveText('Discover');
  await expect(page.locator('dialog')).toBeHidden();
  expect(await page.evaluate(() => window.foolscapBack())).toBe(true);
  await expect(page.locator('#home')).toBeVisible();
  // The buttons on the screen and the phone's way back agree.
  await page.locator('#home .bar', { hasText: 'News' }).click();
  await expect(page.locator('#list')).toBeVisible();
  await page.getByRole('button', { name: 'Shelves' }).click();
  await expect(page.locator('#home')).toBeVisible();
  await expect.poll(() => page.evaluate(() => history.state.deep)).toBe(0);
  // Discover is on the first screen twice: at the top, and with the shelves.
  await page.locator('#home .bar', { hasText: 'Discover' }).click();
  await expect(page.locator('#list-heading')).toHaveText('Discover');
  expect(podcast).toBeTruthy();
});

test('pictures are held back until asked for, once or for the whole shelf', async ({ page, device }) => {
  // On a shelf that brings nothing by itself. One that downloads has an
  // article's pictures on the device already, and shows them from there.
  await device.call('shelf_set', { shelf: 'news', setting: 'download', value: 'when-asked' });
  await device.follow(device.blog);
  const fetched = [];
  page.on('request', (r) => { if (r.url().endsWith('pixel.png')) fetched.push(r.url()); });
  await page.goto(device.url);
  await page.getByText('On keeping things').click();
  await expect(page.locator('.pictures')).toContainText('One picture not loaded. Loading pictures tells their sites you opened this.');
  await expect(page.locator('.words img')).toBeHidden();
  await page.waitForTimeout(300);
  expect(fetched, 'nothing is fetched before asking').toEqual([]);

  // Just this once.
  await page.getByRole('button', { name: 'Show it' }).click();
  await expect(page.locator('.words img')).toBeVisible();
  await expect(page.locator('.pictures')).toHaveCount(0);
  expect(fetched.length).toBe(1);

  // It was only for that look: opened again, it asks again.
  await page.locator('#entries').getByText('First post').click();
  await page.locator('#entries').getByText('On keeping things').click();
  await expect(page.locator('.pictures')).toBeVisible();
  expect(fetched.length).toBe(1);

  // Never on this shelf: a quiet line, and still a way to see them.
  await page.getByRole('button', { name: 'Never on News' }).click();
  await expect(page.locator('.pictures')).toHaveText('One picture left out. Show it');
  expect(fetched.length).toBe(1);
  expect((await device.call('overview')).shelves[0].settings.pictures).toBe('leave-out');

  // Changed in the shelf's settings to always: shown without asking.
  await page.getByRole('button', { name: 'Shelves' }).or(page.locator('#shelf-list .shelf', { hasText: 'News' })).first().click();
  await page.getByRole('button', { name: 'Shelf settings' }).click();
  await page.getByLabel('Pictures in articles').selectOption({ label: 'show them' });
  await page.getByRole('button', { name: 'Done' }).click();
  await page.getByRole('button', { name: 'Show older and finished' }).click();
  await page.locator('#entries').getByText('On keeping things').click();
  await expect(page.locator('.words img')).toBeVisible();
  await expect(page.locator('.pictures')).toHaveCount(0);
});

test('an article with no pictures says nothing about them', async ({ page, device }) => {
  await device.follow(device.blog);
  await page.goto(device.url);
  await page.getByText('First post').click();
  await expect(page.locator('.words')).toHaveText('Hello.');
  await expect(page.locator('.pictures')).toHaveCount(0);
  // A part that does not apply must leave nothing behind, not the word "null".
  await expect(page.locator('#entry-body')).not.toContainText('null');
  await expect(page.locator('#entry-body')).not.toContainText('undefined');
});

test('on a shelf where finished things stay a while, what was read is still there', async ({ page, device }) => {
  await device.follow(device.blog);
  await page.goto(device.url);
  await page.getByRole('button', { name: 'Shelf settings' }).click();
  await page.getByLabel('When finished').selectOption({ label: 'it stays for a while' });
  await page.getByRole('button', { name: 'Done' }).click();
  await page.getByText('On keeping things').click();
  await expect(page.locator('#entry-body .heard')).toContainText('Read once');
  // Leave the shelf and come back: read, greyed, and still there.
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.locator('#shelf-list .shelf', { hasText: 'News' }).click();
  await expect(page.locator('#entries .title')).toHaveText(['On keeping things', 'لماذا نتعلم العربية', 'First post']);
  await expect(page.locator('#entries li.done .title')).toHaveText('On keeping things');
  await expect(page.locator('#shelf-list .shelf .count')).toHaveText('2');
  // Its days run out (none allowed): gone, as on a shelf where things go.
  await page.getByRole('button', { name: 'Shelf settings' }).click();
  await page.getByLabel('…for how many days').fill('0');
  await page.getByLabel('…for how many days').blur();
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.locator('#entries .title')).toHaveText(['لماذا نتعلم العربية', 'First post']);
});

test('a feed shows its own cover, or its initials where it has none', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await device.follow(device.blog);
  const asked = [];
  page.on('request', (r) => { if (/cover\.png|favicon/.test(r.url())) asked.push(r.url()); });
  await page.goto(device.url);
  // The blog names no picture and its site has no icon: initials.
  await expect(page.locator('#shelf-list .feed', { hasText: 'A Small Blog' }).locator('.art')).toHaveText('AS');
  await expect(page.locator('#entries li .art').first()).toHaveText('AS');
  // The podcast's cover was fetched when it was followed, and kept.
  const cover = page.locator('#shelf-list .feed', { hasText: 'Arabic in Ten Minutes' }).locator('.art img');
  await expect(cover).toHaveAttribute('src', /^blob:/);
  expect(await cover.evaluate((img) => img.decode().then(() => img.naturalWidth)), 'the cover is a real picture').toBeGreaterThan(0);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await expect(page.locator('#entries li .art img')).toHaveCount(3);
  await page.getByRole('button', { name: /^Play Lesson 1/ }).click();
  await expect(page.locator('#now-art img')).toBeVisible();
  expect(asked, 'the page itself asks no site for a cover').toEqual([]);
});

test('a feed has a page of its own that says what it is', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await page.locator('#shelf-list .feed').click();
  await expect(page.locator('#list-heading')).toHaveText('Arabic in Ten Minutes');
  await expect(page.locator('#list-sub')).toHaveText('Layla and Sam');
  await expect(page.locator('#about p')).toHaveText('Short lessons for the bus.');
  await expect(page.locator('#about-art .art img')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Its site' })).toBeVisible();
  await expect(page.getByLabel('Shelf', { exact: true })).toHaveValue('study');
  // An entry names its feed, and that leads back here.
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await expect(page.locator('#about')).toBeHidden();
  await expect(page.locator('#list-sub')).toHaveText('3 in all · oldest first');
  await page.locator('#entries').getByText('Lesson 2: Greetings').click();
  await page.locator('#entry-body .meta').getByRole('button', { name: 'Arabic in Ten Minutes' }).click();
  await expect(page.locator('#about p')).toBeVisible();
});

test('the page takes the colour of the shelf it is on', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await expect(page.locator('body')).toHaveAttribute('data-hue', 'clay');
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await expect(page.locator('body')).toHaveAttribute('data-hue', 'plum');
  await page.locator('#shelf-list .feed').click();
  await expect(page.locator('body')).toHaveAttribute('data-hue', 'moss');
});

test('the lesser things to do are under More, out of the way', async ({ page, device }) => {
  await page.goto(device.url);
  await expect(page.getByRole('button', { name: 'Fetch new' })).toBeHidden();
  await page.getByRole('button', { name: 'More', exact: true }).click();
  for (const name of ['Fetch new', 'New shelf', 'Your devices…', 'Backup, import and export…']) await expect(page.getByRole('button', { name })).toBeVisible();
  // Each on one line, their words beginning in one column: found in use,
  // the longest wrapped and sat in from the rest.
  for (const size of [WIDE, PHONE]) {
    await page.setViewportSize(size);
    const items = await page.evaluate(() => [...document.querySelectorAll('#more-menu button')].map((b) => {
      const words = document.createRange();
      words.selectNodeContents(b);
      return { left: Math.round(words.getBoundingClientRect().left), height: Math.round(b.getBoundingClientRect().height) };
    }));
    expect(new Set(items.map((i) => i.left)).size).toBe(1);
    expect(new Set(items.map((i) => i.height)).size).toBe(1);
  }
  await page.setViewportSize(WIDE);
  await page.locator('#list-heading').click();
  await expect(page.getByRole('button', { name: 'Fetch new' })).toBeHidden();
});

test('an entry says what is so in one line, with the rest under its three dots', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep');
  await device.call('shelf_set', { shelf: 'keep', setting: 'show', value: 'list' }); // one list: by feed has a test of its own
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.locator('#entries').getByText('Lesson 2: Greetings').click();
  // Nothing is so yet: no line, and two buttons beside the dots.
  await expect(page.locator('#entry-body .state')).toHaveCount(0);
  await expect(page.locator('#entry-body .actions > button')).toHaveText(['Play', 'Pin', '']);
  await expect(page.locator('#entry-menu')).toBeHidden();

  await page.getByRole('button', { name: 'More for this' }).click();
  await expect(page.locator('#entry-menu button')).toHaveText(['Play next', 'Play last', 'Download', 'Mark as finished']);
  await expect(page.getByLabel('Keep on a shelf')).toBeVisible();
  // Pressing elsewhere, or Escape, puts it away.
  await page.keyboard.press('Escape');
  await expect(page.locator('#entry-menu')).toBeHidden();

  await more(page, 'Mark as finished');
  await expect(page.locator('#entry-menu')).toBeHidden();
  await expect(page.locator('#entry-body .state')).toHaveText('Heard once, last today');
  await more(page, 'Download');
  await expect(page.locator('#entry-body .state')).toContainText('On this device');
  // The line opens the same menu.
  await page.locator('#entry-body .state').click();
  await expect(page.locator('#entry-menu button')).toHaveText(['Play next', 'Play last', 'Remove download', 'Mark as new']);
  await page.locator('#entry-body h2').click();
  await expect(page.locator('#entry-menu')).toBeHidden();
});

test('the side menu on a phone runs the height of the screen, playing or not', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep');
  await page.setViewportSize({ width: 384, height: 824 });
  await page.goto(device.url);
  await page.locator('#home .bar:not(.plain)', { hasText: 'Keep' }).click();
  await page.locator('#entries li', { hasText: 'Lesson 3' }).getByRole('button', { name: /^Play/ }).click();
  await expect(page.locator('#player')).toBeVisible();
  // The menu slides over the player, so it keeps no room for it.
  await page.evaluate(() => { document.body.dataset.menu = ''; });
  const more = await page.locator('#more').boundingBox();
  expect(more.y + more.height).toBeGreaterThan(824 - 30);
  await page.evaluate(() => document.getElementById('audio').pause());
});

test('a shelf\'s settings are a page, not a box over the screen: the whole screen on a phone, with the phone\'s way back', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await page.setViewportSize({ width: 384, height: 824 });
  await page.goto(device.url);
  await page.locator('#home .bar:not(.plain)', { hasText: 'Study' }).click();
  await page.getByRole('button', { name: 'Shelf settings' }).click();
  const sheet = page.locator('dialog');
  await expect(sheet.locator('h3')).toHaveText('How this shelf treats things');
  const box = await sheet.boundingBox();
  expect([box.x, box.y, box.width, box.height]).toEqual([0, 0, 384, 824]);
  // Rows in groups under small headings, the name on the left and its choice on the right.
  await expect(sheet.locator('h4')).toHaveText(['What is on it', 'Playing', 'Downloads', 'Reading']);
  const row = await sheet.locator('label', { hasText: 'When one ends' }).boundingBox();
  const choice = await sheet.locator('label', { hasText: 'When one ends' }).locator('select').boundingBox();
  expect(choice.x).toBeGreaterThan(row.x + row.width / 3);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(384);
  // A change takes effect as it is made, and the phone's way back closes the page and nothing more.
  await sheet.locator('label', { hasText: 'When one ends' }).locator('select').selectOption('shelf');
  await expect.poll(async () => (await device.call('overview')).shelves.find((s) => s.id === 'study').settings.repeat).toBe('shelf');
  await page.goBack();
  await expect(sheet).toBeHidden();
  await expect(page.locator('#list-heading')).toHaveText('Study');
  await expect(page.locator('#list')).toBeVisible();

  // On the desktop it is the right-hand pane, beside the list.
  await page.setViewportSize({ width: 1280, height: 800 });
  await page.getByRole('button', { name: 'Shelf settings' }).click();
  const wide = await sheet.boundingBox();
  const list = await page.locator('#list').boundingBox();
  expect(wide.x).toBeGreaterThanOrEqual(list.x + list.width - 1);
  await sheet.getByRole('button', { name: 'Back' }).click();
  await expect(sheet).toBeHidden();
});

test('on a phone, a page asked for from the side menu takes the menu\'s place', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep');
  await page.setViewportSize({ width: 384, height: 824 });
  await page.goto(device.url);
  await page.getByRole('button', { name: 'Menu' }).click();
  await expect(page.locator('#shelves')).toBeVisible();
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: 'New shelf' }).click();
  // The menu is gone and the page has the screen, in front of everything.
  const sheet = page.locator('dialog');
  await expect(sheet.locator('h3')).toHaveText('A new shelf');
  await expect(page.locator('#shelves')).toBeHidden();
  await expect(page.locator('#shade')).toBeHidden();
  // It can be used: pressing in it does not send it away.
  await sheet.locator('input[type=text]').click();
  await expect(sheet).toBeVisible();
  // One step back leaves the first screen, with no menu and no page.
  await page.goBack();
  await expect(sheet).toBeHidden();
  await expect(page.locator('#shelves')).toBeHidden();
  await expect(page.locator('#home')).toBeVisible();

  // And a shelf can be made that way.
  await page.getByRole('button', { name: 'Menu' }).click();
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: 'New shelf' }).click();
  await sheet.locator('input[type=text]').fill('Cooking');
  await sheet.getByRole('button', { name: 'Make it' }).click();
  await expect.poll(async () => (await device.call('overview')).shelves.map((s) => s.name)).toContain('Cooking');
  // A new shelf opens on its settings, to be set up; done, it is there.
  await expect(sheet.locator('h3')).toHaveText('How this shelf treats things');
  await sheet.getByRole('button', { name: 'Done' }).click();
  await expect(sheet).toBeHidden();
  await expect(page.locator('#list-heading')).toHaveText('Cooking');
  await page.goBack();
  await expect(page.locator('#home')).toBeVisible();
});

test('Keep shows each feed with what is next, and a shelf can be set either way', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep');
  await device.follow(device.blog, 'keep');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  // One line for each feed, and under it the one entry that is next.
  await expect(page.locator('#entries .pane .pane-bar b')).toHaveText(['A Small Blog', 'Arabic in Ten Minutes']);
  await expect(page.locator('#entries .pane-next i')).toHaveText(['Next', 'Next']);
  await expect(page.locator('#entries .pane-next .title')).toHaveCount(2);
  await expect(page.locator('#list-sub')).toContainText('by feed');
  const lessons = page.locator('#entries .pane', { hasText: 'Arabic in Ten Minutes' });
  // What the feed says of itself is in its pane, with its cover.
  await expect(lessons.locator('.pane-top .about')).toContainText('Short lessons');
  await expect(lessons.locator('.pane-top .art')).toBeVisible();
  const waiting = (await device.entries({ feed: (await device.call('overview')).shelves.find((s) => s.id === 'keep').feeds.find((f) => f.title.startsWith('Arabic')).id, everything: true })).length;
  await expect(lessons.locator('.pane-bar span')).toHaveText(`${waiting} waiting`);

  // Part heard, a feed comes first and that entry is what is next.
  const all = await device.entries({ shelf: 'keep', everything: true });
  const lesson = all.find((e) => e.title.startsWith('Lesson 1'));
  await device.call('position', { key: lesson.key, seconds: 4 });
  await page.reload();
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await expect(page.locator('#entries .pane-bar b').first()).toHaveText('Arabic in Ten Minutes');
  await expect(page.locator('#entries .pane-next .title').first()).toHaveText(lesson.title);
  // What is next opens as any entry does.
  await page.locator('#entries .pane-next .what').first().click();
  await expect(page.locator('#entry-body h2')).toHaveText(lesson.title);

  // The feed's line opens its own list, with everything in it.
  await page.locator('#entries .pane', { hasText: 'Arabic in Ten Minutes' }).locator('.pane-bar').click();
  await expect(page.locator('#list-heading')).toHaveText('Arabic in Ten Minutes');
  await expect(page.locator('#entries .pane')).toHaveCount(0);
  await expect(page.locator('#entries li .title')).toHaveCount(waiting);

  // Set to one list in the shelf's settings, it is one list.
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.getByRole('button', { name: 'Shelf settings' }).click();
  await page.locator('.sheet label', { hasText: /^Show/ }).locator('select').selectOption('list');
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.locator('#entries .pane')).toHaveCount(0);
  await expect(page.locator('#entries li .title').first()).toBeVisible();
  // News starts as one list.
  expect((await device.call('entries', { shelf: 'news' })).groups).toBeNull();
});

test('on a phone an article opens at its top, wherever the last one was left', async ({ page, device }) => {
  // Found in use: the next article opened part way down, where the last was left.
  await page.setViewportSize({ width: 360, height: 220 });
  await device.follow(device.blog);
  await page.goto(device.url);
  await page.locator('#home .bar:not(.plain)', { hasText: 'News' }).click();
  await page.locator('#entries').getByText('On keeping things').click();
  await expect(page.locator('#entry-body h2')).toHaveText('On keeping things');
  await page.locator('#entry-body h2').hover();
  await page.mouse.wheel(0, 600);
  await expect.poll(() => page.locator('#entry').evaluate((el) => el.scrollTop)).toBeGreaterThan(40);
  // Back as the phone's own way back goes.
  await page.goBack();
  await expect(page.locator('#list')).toBeVisible();
  await page.locator('#entries').getByText('First post').click();
  await expect(page.locator('#entry-body h2')).toHaveText('First post');
  // It is long enough to have been left part way down, had it been.
  expect(await page.locator('#entry').evaluate((el) => el.scrollHeight - el.clientHeight)).toBeGreaterThan(40);
  expect(await page.locator('#entry').evaluate((el) => el.scrollTop)).toBe(0);
});

test('About says what the app is, and its two links leave by the front door', async ({ page, device }) => {
  await page.goto(device.url);
  await page.evaluate(() => { window.opened = []; window.open = (a) => window.opened.push(a); });
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: 'About Foolscap…' }).click();
  await expect(page.locator('.sheet h3')).toHaveText('About Foolscap');
  await expect(page.locator('#about-version')).toHaveText(/^Version \d+\.\d+\.\d+\. Free to use, change and share, under the MIT licence\.$/);
  await page.locator('#about-code').click();
  await page.locator('#about-coffee').click();
  expect(await page.evaluate(() => window.opened)).toEqual(['https://github.com/tinpotnick/foolscap', 'https://buymeacoffee.com/tinpotnick']);
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.locator('dialog')).toBeHidden();
});

test('something is found by name within a feed, older and finished too', async ({ page, device }) => {
  // News lets finished things go. One looked for by name is found all the same.
  await device.follow(device.news, 'news');
  const all = await device.entries({ shelf: 'news', everything: true });
  const gone = all[0];
  await device.call('done', { key: gone.key });
  const word = gone.title.split(/\s+/).find((w) => w.length > 4);
  await page.goto(device.url);
  await page.locator('#shelf-list .feed').first().click();
  await expect(page.locator('#entries li', { hasText: gone.title })).toHaveCount(0);
  await expect(page.locator('#find')).toBeHidden();

  await page.getByRole('button', { name: /^Find in / }).click();
  await expect(page.locator('#find-box')).toBeFocused();
  await page.locator('#find-box').fill(word.toUpperCase());
  await expect(page.locator('#entries li', { hasText: gone.title })).toHaveCount(1);
  const shown = await page.locator('#entries li').count();
  expect(shown).toBeLessThan(all.length);
  await expect(page.locator('#list-sub')).toHaveText(/found, older and finished too$/);
  // While finding, the box keeps its place and its words; "show older" has nothing to add.
  await expect(page.locator('#find-box')).toBeFocused();
  await expect(page.locator('#list > .toggle')).toHaveCount(0);

  // Words that are nowhere: it says what was looked through.
  await page.locator('#find-box').fill('zzzz qqqq');
  await expect(page.locator('#entries .note')).toContainText('Nothing here has those words.');

  // Done, and the list is as it was.
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.locator('#find')).toBeHidden();
  await expect(page.locator('#entries li', { hasText: gone.title })).toHaveCount(0);
  await expect(page.locator('#list > .toggle')).toHaveText('Show older and finished');
  // The same on a shelf, across its feeds.
  await page.locator('#shelf-list .shelf', { hasText: 'News' }).click();
  await page.getByRole('button', { name: 'Find in News' }).click();
  await page.locator('#find-box').fill(word);
  await expect(page.locator('#entries li', { hasText: gone.title })).toHaveCount(1);
  // Typing in the box does not set off the keys that act on what is open.
  await page.locator('#entries li', { hasText: gone.title }).click();
  await page.locator('#find-box').fill(`${word} f`);
  await page.locator('#find-box').fill(word);
  expect((await device.entries({ shelf: 'news', everything: true })).find((e) => e.key === gone.key).done).toBe(true);
});
