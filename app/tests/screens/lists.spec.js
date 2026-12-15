// Discover: finding things to follow (SPEC.md §6). Lists that people
// keep, a name looked for in them and then, if asked, in Apple's
// catalogue, and an address. A screen of its own, with no dialogs.
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test, expect, shortList, PHONE } from './helpers.js';

const discover = (page) => page.locator('#shelf-list').getByRole('button', { name: 'Discover' }).click();
const found = (page) => page.locator('#entry-body .found');
const row = (page, title) => found(page).locator('li', { hasText: title });
const listRow = (page, title) => page.locator('#discover .tile', { hasText: title });
const box = (page) => page.getByLabel('A name or an address');

test('Discover is in the menu beside the scrapbook, with one box for a name or an address, and lists to browse', async ({ page, device }) => {
  await page.goto(device.url);
  await expect(page.locator('#shelf-list > button').last()).toHaveText('Discover');
  await expect(page.locator('#shelf-list > button').nth(-2)).toHaveText('Scrapbook');
  await discover(page);
  await expect(page.locator('#list-heading')).toHaveText('Discover');
  await expect(page.locator('#shelf-list .discover')).toHaveAttribute('aria-current', 'true');
  // The one box says what it will do with what is typed.
  const go = page.locator('.omnibox .primary');
  await expect(go).toHaveText('Go');
  await box(page).fill('example.org');
  await expect(go).toHaveText('Follow');
  await box(page).fill('https://example.org/mine.opml');
  await expect(go).toHaveText('Open');
  await box(page).fill('in our time');
  await expect(go).toHaveText('Go');
  await box(page).fill('');
  // A shelf is chosen in one press, and says which is chosen.
  await expect(page.getByRole('radio')).toHaveText(['News', 'Keep', 'Study']);
  await expect(page.getByRole('radio', { name: 'News' })).toHaveAttribute('aria-checked', 'true');
  await page.getByRole('radio', { name: 'Keep' }).click();
  await expect(page.getByRole('radio', { name: 'Keep' })).toHaveAttribute('aria-checked', 'true');
  await expect(page.getByRole('radio', { name: 'News' })).toHaveAttribute('aria-checked', 'false');
  await expect(page.locator('.way .private')).toHaveText('Your lists are looked in first. Nobody else is asked unless you say so.');
  await expect(page.locator('.browse h3')).toHaveText('Browse lists');
  await expect(page.locator('.tile .name')).toHaveText(['The open index', 'Bring in feeds']);
  // Nothing is a dialog, and it fills the window beside the menu: in a
  // wide window the open index is there to begin with.
  await expect(page.locator('dialog')).toBeHidden();
  await expect(found(page).locator('h2')).toHaveText('The open index');
  // Going back to a shelf leaves nothing of it behind.
  await page.locator('#shelf-list .shelf', { hasText: 'News' }).click();
  await expect(page.locator('#discover')).toBeHidden();
  await expect(page.locator('#entry-body')).toHaveText('Choose something to read or hear.');
});

test('the open index leads to a list, and a feed is followed from it onto a chosen shelf', async ({ page, device }) => {
  await page.goto(device.url);
  await discover(page);
  await expect(page.locator('.browse')).toContainText('A list is someone\'s own choice of feeds');
  await listRow(page, 'The open index').click();
  await expect(found(page).locator('h2')).toHaveText('The open index');
  await expect(found(page).locator('.kept')).toContainText('A list kept by People who use Foolscap, at 127.0.0.1');
  await expect(found(page).locator('li.under')).toHaveText(['By subject']);

  // It points to another list by a path alone.
  await found(page).getByRole('button', { name: /Short lists/ }).click();
  await expect(found(page).locator('h2')).toHaveText('Short lists');
  await expect(found(page).locator('.kept')).toContainText('Nothing is followed from it unless you say so.');
  await expect(found(page).locator('li .name')).toHaveText(['Arabic in Ten Minutes', 'A Small Blog']);
  await expect(row(page, 'Arabic in Ten Minutes').locator('.says')).toHaveText('Short lessons for the bus.');
  // Opening a list follows nothing.
  await expect(page.locator('#shelf-list .feed')).toHaveCount(0);

  await page.getByLabel('Put them on').selectOption({ label: 'Study' });
  await page.getByRole('button', { name: 'Follow Arabic in Ten Minutes' }).click();
  await expect(row(page, 'Arabic in Ten Minutes').locator('.act')).toHaveText('On Study');
  await expect(page.locator('#shelf-list .feed')).toHaveText(['Arabic in Ten Minutes']);
  await expect(row(page, 'A Small Blog').locator('.act button')).toHaveText('Follow');
  // Following from a list does not take you away from it.
  await expect(page.locator('#list-heading')).toHaveText('Discover');

  // The way up is the list it came from.
  await found(page).getByRole('button', { name: 'The open index' }).click();
  await expect(found(page).locator('h2')).toHaveText('The open index');

  // Following the list itself puts it among yours.
  await page.getByRole('button', { name: 'Follow this list' }).click();
  await expect(page.locator('#notice')).toContainText('Following the list The open index');
  await expect(page.getByRole('button', { name: 'Stop following this list' })).toBeVisible();
  await expect(page.locator('#discover .tile .name')).toHaveText(['The open index', 'Bring in feeds']);
  await expect(listRow(page, 'The open index').locator('.says')).toContainText('kept by People who use Foolscap');
  await expect(listRow(page, 'The open index').locator('.count')).toHaveText('names 1');
});

test('a list shows each thing\'s own picture, fetched once it is on screen and then kept', async ({ page, device }) => {
  await page.goto(device.url);
  await discover(page);
  await box(page).fill(device.short);
  await page.getByRole('button', { name: 'Open', exact: true }).click();
  // The podcast's picture is named by the list. The blog has none, and
  // its site has no icon, so its initials stay.
  await expect(row(page, 'Arabic in Ten Minutes').locator('.art img')).toBeVisible();
  await expect(row(page, 'A Small Blog').locator('.art')).toHaveText('AS');
  await expect(row(page, 'A Small Blog').locator('.art img')).toHaveCount(0);
  // Kept: the shell hands it over again without the file being there.
  writeFileSync(path.join(device.extra, 'cover.png'), 'gone');
  expect(await device.call('art', { address: device.podcast, picture: `${device.url}extra/cover.png`, site: null })).toMatch(/^data:image\/png;base64,/);
  expect(await device.call('art', { address: device.blog, picture: null, site: null })).toBeNull();
});

test('a followed list shows what its keeper added and dropped, until it has been looked at', async ({ page, device }) => {
  await device.call('list_follow', { address: device.short });
  // The keeper adds one and drops one, a moment later: what a list held
  // when it was first fetched is not news, and times are kept in seconds.
  await page.waitForTimeout(1100);
  writeFileSync(path.join(device.extra, 'short.opml'), shortList(device.url, ['podcast', 'news']));
  await device.call('list_open', { address: device.short, again: true });

  await page.setViewportSize(PHONE);
  await page.goto(device.url);
  await page.locator('#home .bar', { hasText: 'Discover' }).click();
  await expect(listRow(page, 'Short lists').locator('.count')).toHaveText('1 new');

  await listRow(page, 'Short lists').click();
  await expect(found(page).locator('li .name')).toHaveText(['Arabic in Ten Minutes', 'The Long Field', 'A Small Blog']);
  await expect(row(page, 'The Long Field').locator('.says')).toHaveText('Added · Slow news.');
  await expect(row(page, 'A Small Blog').locator('.says')).toHaveText('Dropped from the list');
  await expect(found(page).locator('li.under')).toHaveText(['No longer on the list']);

  // Seen once, it is not news the next time.
  await page.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(listRow(page, 'Short lists')).toBeVisible();
  await expect(listRow(page, 'Short lists').locator('.count')).toHaveText('names 2');

  // Stopping leaves what was followed from it alone.
  await listRow(page, 'Short lists').click();
  await page.getByRole('button', { name: 'Follow Arabic in Ten Minutes' }).click();
  await expect(row(page, 'Arabic in Ten Minutes').locator('.act')).toHaveText('On News');
  await page.getByRole('button', { name: 'Stop following this list' }).click();
  await expect(page.locator('#notice')).toContainText('What you followed from it stays.');
  expect((await device.call('lists')).lists).toEqual([]);
  expect((await device.call('overview')).shelves.flatMap((s) => s.feeds.map((f) => f.title))).toEqual(['Arabic in Ten Minutes']);
});

test('a name is looked for in the lists kept on the device, and Apple is asked only when told to', async ({ page, device }) => {
  // The list was opened once, so it is kept here.
  await device.call('list_open', { address: device.short });
  await device.follow(device.blog, 'keep');
  await page.goto(device.url);
  await discover(page);
  const box = page.getByLabel('A name or an address');
  const look = page.locator('.omnibox .primary');
  await box.fill('arabic ten');
  await look.click();
  await expect(found(page).locator('h2')).toHaveText('“arabic ten”');
  await expect(found(page).locator('h4')).toHaveText(['In your lists · nobody was asked', 'Ask a catalogue']);
  await expect(found(page).locator('li .name')).toHaveText(['Arabic in Ten Minutes']);
  await expect(found(page).locator('li .says')).toHaveText('in Short lists · Short lessons for the bus.');
  await expect(found(page).locator('.asked.offer')).toContainText('Asking sends the one you choose the words you typed and nothing else.');
  // Each a card of its own: who it is, one button to ask now, and the standing choice under it.
  await expect(found(page).locator('.source b')).toHaveText(['Apple', 'fyyd']);
  await expect(found(page).locator('.source .primary')).toHaveText(['Ask', 'Ask']);
  await expect(found(page).locator('.source .every')).toHaveText(['Ask every time I look for a name', 'Ask every time I look for a name']);
  await found(page).getByRole('button', { name: 'Follow Arabic in Ten Minutes' }).click();
  await expect(found(page).locator('li .act')).toHaveText('On News');
  // What was typed is still in its box.
  await expect(box).toHaveValue('arabic ten');

  // What is followed already is said to be, and is a press away.
  await box.fill('small');
  await look.click();
  await expect(found(page).locator('li .says')).toHaveText('You follow it, on Keep');

  // Not there: plain words, and Apple offered. Asked once, it answers
  // with what is not already shown, and says who answered.
  await box.fill('field');
  await look.click();
  await expect(found(page).locator('h4')).toHaveText(['Not in your lists', 'Ask a catalogue']);
  await found(page).getByRole('button', { name: 'Ask Apple this once' }).click();
  await expect(found(page).locator('h4')).toHaveText(['Not in your lists', 'From Apple\'s catalogue', 'Ask another catalogue']);
  // What it names that is followed already is said to be.
  await expect(found(page).locator('.asked li .name')).toHaveText(['Arabic in Ten Minutes', 'The Long Field']);
  await expect(found(page).locator('.asked li .says')).toHaveText(['Layla and Sam · Education', 'A Field Somewhere · News']);
  await expect(found(page).locator('.asked li .act')).toHaveText(['On News', 'Follow']);
  await expect(row(page, 'The Long Field').locator('.art img')).toBeVisible();
  // Nothing is left over under the answers.
  await expect(found(page).locator('.asked').first()).not.toContainText('null');
  // There is a second catalogue, so finding does not hang on one company.
  // It adds only what is not shown already, under its own name.
  await found(page).getByRole('button', { name: 'Ask fyyd this once' }).click();
  await expect(found(page).locator('h4')).toHaveText(['Not in your lists', 'From Apple\'s catalogue', 'From fyyd\'s catalogue']);
  await expect(found(page).locator('.asked').nth(1).locator('li .name')).toHaveText(['A Quiet Hour']);

  // Its name opens more about it, before following: what it says of
  // itself and the latest in it. Back is the answers again.
  await row(page, 'The Long Field').getByRole('button', { name: /The Long Field/ }).first().click();
  await expect(found(page).locator('h2')).toHaveText('The Long Field');
  await expect(found(page).locator('h4')).toContainText('The latest of');
  await expect(found(page).locator('.latest li')).not.toHaveCount(0);
  await expect(found(page)).toContainText('Nothing is kept from it unless you follow it.');
  await expect(found(page).getByLabel('Put it on')).toBeVisible();
  expect((await device.call('overview')).shelves.flatMap((s) => s.feeds.map((f) => f.title))).not.toContain('The Long Field');
  await found(page).getByRole('button', { name: 'Back', exact: true }).click();
  await expect(found(page).locator('h2')).toHaveText('“field”');
  await expect(found(page).getByRole('button', { name: 'Stop asking Apple every time' })).toHaveCount(0);

  // Once is once: the next name is not sent anywhere.
  await box.fill('long');
  await look.click();
  await expect(found(page).locator('h4')).toHaveText(['Not in your lists', 'Ask a catalogue']);
  // Always, and it is asked from then on, until told to stop.
  await found(page).getByRole('button', { name: 'Always ask Apple' }).click();
  await expect(found(page).locator('.asked li .name')).toContainText(['The Long Field']);
  await box.fill('long field');
  await look.click();
  await expect(found(page).locator('.asked li .name')).toContainText(['The Long Field']);
  await found(page).getByRole('button', { name: 'Follow The Long Field' }).click();
  await expect(row(page, 'The Long Field').locator('.act')).toHaveText('On News');
  await found(page).getByRole('button', { name: 'Stop asking Apple every time' }).click();
  await expect(page.locator('#notice')).toHaveText('Apple will be asked only when you say.');
  expect((await device.call('device')).settings['ask-apple']).toBe(0);
  expect((await device.call('device')).settings['ask-fyyd']).toBe(0);

  // An address typed where a name goes is followed all the same.
  await box.fill(device.quiet);
  await look.click();
  await expect(page.locator('#list-heading')).not.toHaveText('Discover');
  expect((await device.call('overview')).shelves.flatMap((s) => s.feeds).length).toBe(4);
});

test('on a phone each list is a screen, and the way back goes up one list at a time', async ({ page, device }) => {
  await page.setViewportSize(PHONE);
  await page.goto(device.url);
  await page.getByRole('button', { name: 'Discover' }).first().click();
  // Nothing is opened until asked for: the ways in have the screen.
  await expect(page.locator('#discover')).toBeVisible();
  await expect(page.locator('#entry')).toBeHidden();
  // One that is not a list is refused in plain words.
  await box(page).fill(`${device.url}extra/podcast.xml?as=list.opml`);
  await page.getByRole('button', { name: 'Open', exact: true }).click();
  await expect(found(page).locator('h2')).toHaveText('That list could not be opened');
  await expect(found(page).locator('.problem')).toHaveText('That address does not hold a list of feeds.');
  await page.getByRole('button', { name: 'Back', exact: true }).click();
  await expect(box(page)).toHaveValue(`${device.url}extra/podcast.xml?as=list.opml`);
  // A list whose address does not say it is one is opened all the same.
  writeFileSync(path.join(device.extra, 'plain-list'), shortList(device.url));
  await box(page).fill(`${device.url}extra/plain-list`);
  await page.getByRole('button', { name: 'Follow', exact: true }).click();
  await expect(found(page).locator('h2')).toHaveText('Short lists');
  await page.getByRole('button', { name: 'Back', exact: true }).click();

  await listRow(page, 'The open index').click();
  await expect(found(page).locator('h2')).toHaveText('The open index');
  await expect(page.locator('#discover')).toBeHidden();
  await found(page).getByRole('button', { name: /Short lists/ }).click();
  await expect(found(page).locator('h2')).toHaveText('Short lists');
  // It fits the screen, with nothing off its side.
  const fits = await page.locator('#entry').evaluate((d) => d.scrollWidth <= d.clientWidth && d.getBoundingClientRect().right <= window.innerWidth);
  expect(fits).toBe(true);
  // The phone's way back: the index, then the ways in, then the shelves.
  expect(await page.evaluate(() => window.foolscapBack())).toBe(true);
  await expect(found(page).locator('h2')).toHaveText('The open index');
  expect(await page.evaluate(() => window.foolscapBack())).toBe(true);
  await expect(page.locator('#discover')).toBeVisible();
  expect(await page.evaluate(() => window.foolscapBack())).toBe(true);
  await expect(page.locator('#home')).toBeVisible();
  expect(await page.evaluate(() => window.foolscapBack())).toBe(false);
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

test('Discover fits a narrow phone: nothing pushes the screen sideways', async ({ page, device }) => {
  await page.setViewportSize({ width: 360, height: 780 });
  await page.goto(device.url);
  await page.locator('#home .discover').click();
  await expect(page.locator('#omnibox')).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(360);
  const box = await page.locator('.way').boundingBox();
  expect(box.x + box.width).toBeLessThanOrEqual(360);
});

test('a feed link handed to the app is looked at in Discover, and nothing is followed by opening it', async ({ page, device }) => {
  await page.goto(device.url);
  await expect(page.locator('#shelf-list .shelf').first()).toBeVisible();
  // As a browser hands it over: the feed's address behind feed:
  expect(await page.evaluate((a) => window.foolscapOpen(`feed:${a}`), device.podcast)).toBe(true);
  await expect(page.locator('#omnibox')).toHaveValue(device.podcast);
  await expect(page.locator('#entry-body h2')).toHaveText('Arabic in Ten Minutes');
  await expect(page.locator('#entry-body').getByRole('button', { name: 'Follow' })).toBeVisible();
  expect((await device.call('overview')).shelves.flatMap((s) => s.feeds)).toHaveLength(0);

  // Shared text with an address somewhere in it is taken the same way,
  // feed: with slashes means the web, and text with no address is left alone.
  expect(await page.evaluate((a) => window.foolscapOpen(`Worth a listen: ${a} (sent from a browser)`), device.podcast)).toBe(true);
  expect(await page.evaluate(() => linkIn('feed://example.org/rss.xml'))).toBe('https://example.org/rss.xml');
  expect(await page.evaluate(() => linkIn('podcast:https://example.org/show'))).toBe('https://example.org/show');
  expect(await page.evaluate(() => window.foolscapOpen('nothing to open here'))).toBe(false);

  // Followed from there, it goes on the shelf chosen.
  await page.locator('#entry-body').getByRole('button', { name: 'Follow' }).click();
  await expect.poll(async () => (await device.call('overview')).shelves.flatMap((s) => s.feeds).length).toBe(1);
});

test('on a phone, back from looking at one thing shows what was found as it was left, with one way back', async ({ page, device }) => {
  // Found in use: two Backs on the page, and back to nothing, to look again.
  await page.setViewportSize({ width: 384, height: 420 });
  await page.goto(device.url);
  await page.getByRole('button', { name: 'Discover' }).first().click();
  await box(page).fill('arabic');
  await page.locator('.omnibox .primary').click();
  await found(page).getByRole('button', { name: 'Ask Apple this once' }).click();
  await expect(found(page).locator('h4').nth(1)).toHaveText('From Apple\'s catalogue');
  const names = await found(page).locator('li .name').allTextContents();
  expect(names.length).toBeGreaterThan(0);
  // Part way down, one is looked at.
  await page.locator('#entry').evaluate((el) => { el.scrollTop = 120; });
  const place = await page.locator('#entry').evaluate((el) => el.scrollTop);
  expect(place).toBeGreaterThan(20);
  await found(page).locator('li .thing').first().click();
  await expect(found(page).locator('.about-it h2')).toHaveText(names[0]);
  await expect(page.locator('#entry button:visible', { hasText: /^Back$/ })).toHaveCount(1);
  await page.locator('#entry button:visible', { hasText: /^Back$/ }).click();
  // What Apple answered is still there, at the same place, and nobody was asked again.
  await expect(found(page).locator('h2')).toHaveText('“arabic”');
  await expect(found(page).locator('li .name')).toHaveText(names);
  await expect(found(page).locator('h4').nth(1)).toHaveText('From Apple\'s catalogue');
  expect(await page.locator('#entry').evaluate((el) => el.scrollTop)).toBe(place);
  // The phone's own way back does the same.
  await found(page).locator('li .thing').first().click();
  await expect(found(page).locator('.about-it h2')).toHaveText(names[0]);
  await page.goBack();
  await expect(found(page).locator('li .name')).toHaveText(names);
});

test('the shelf chosen on Discover\'s front is the one offered where things are found', async ({ page, device }) => {
  // Found in use: Study was chosen, and what was found was offered for News.
  await device.call('list_open', { address: device.short });
  await page.goto(device.url);
  await discover(page);
  // The shelf comes before the box, and the button to go is last.
  const order = await page.locator('#discover form').evaluate((f) => [...f.children].map((c) => c.className || c.tagName));
  expect(order).toEqual(['onto', 'LABEL', 'omnibox']);
  await page.getByRole('radio', { name: 'Study' }).click();
  await page.getByLabel('A name or an address').fill('arabic ten');
  await page.locator('.omnibox .primary').click();
  await expect(found(page).getByLabel('Put them on')).toHaveValue('study');
  // Changed where things were found, it is changed on the front too.
  await found(page).getByLabel('Put them on').selectOption({ label: 'Keep' });
  await expect(page.getByRole('radio', { name: 'Keep' })).toHaveAttribute('aria-checked', 'true');
  await found(page).getByRole('button', { name: 'Follow Arabic in Ten Minutes' }).click();
  await expect(found(page).locator('li .act')).toHaveText('On Keep');
});
