// Playing: the shelf's speed and skips, where it stopped, finishing, and
// repeating a stretch. The recording is a 20 second tone the bridge serves.
import { test, expect, playing, PHONE, WIDE } from './helpers.js';

const row = (page, title) => page.locator('#entries li', { hasText: title });

test('an episode plays at its shelf speed and remembers where it stopped', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await row(page, 'Lesson 1').getByRole('button', { name: /^Play/ }).click();
  await expect(page.locator('#player')).toBeVisible();
  await expect(page.locator('#now-title')).toHaveText('Lesson 1: The alphabet');
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(1);
  expect((await playing(page)).rate).toBe(0.8);
  await expect(page.locator('#speed')).toHaveValue('0.8');

  await page.locator('#skip-forward').click(); // Study skips 10 forward
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(11);
  await page.locator('#skip-back').click(); // and 5 back
  expect((await playing(page)).at).toBeLessThan(11);

  await page.getByRole('button', { name: 'Pause', exact: true }).click();
  const stopped = (await playing(page)).at;
  await expect.poll(async () => (await device.entries({ shelf: 'study' }))[0].position).toBeCloseTo(stopped, 0);
  await expect(row(page, 'Lesson 1').locator('.progress')).toBeVisible();

  // Closed and opened again, it offers to carry on from there.
  await page.reload();
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await row(page, 'Lesson 1').click();
  await expect(page.locator('#entry-body .actions .primary')).toContainText('Play from 0:0');
  await page.locator('#entry-body .actions .primary').click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(stopped);
});

test('changing the speed in the player changes it for the shelf', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await row(page, 'Lesson 3').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await page.locator('#speed').selectOption('1.5');
  await expect.poll(async () => (await playing(page)).rate).toBe(1.5);
  await expect.poll(async () => (await device.call('overview')).shelves.find((s) => s.id === 'keep').settings.speed).toBe(1.5);
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
});

test('on News a finished episode goes; on Study it stays, is counted, and plays again', async ({ page, device }) => {
  const feed = await device.follow(device.podcast);
  await page.goto(device.url);
  await row(page, 'Lesson 3').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await page.evaluate(() => { document.getElementById('audio').currentTime = 19; });
  await expect(row(page, 'Lesson 3')).toHaveCount(0);
  await expect(page.locator('#shelf-list .shelf .count')).toHaveText('2');
  expect((await playing(page)).paused).toBe(true);

  await device.call('move', { feed, shelf: 'study' });
  await page.reload();
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await expect(row(page, 'Lesson 3')).toHaveClass(/done/);
  await row(page, 'Lesson 3').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  expect((await playing(page)).at, 'a finished one starts from the beginning').toBeLessThan(5);
  await page.evaluate(() => { document.getElementById('audio').currentTime = 19; });
  await expect(row(page, 'Lesson 3').locator('.meta')).toContainText('heard twice');
  // Study repeats the same one.
  await expect.poll(async () => { const p = await playing(page); return !p.paused && p.at < 5; }).toBe(true);
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
});

test('a stretch can be repeated', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await row(page, 'Lesson 2').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(1);
  await page.getByRole('button', { name: 'Repeat from here' }).click();
  const from = (await playing(page)).at;
  await page.waitForTimeout(1500);
  await page.getByRole('button', { name: 'to here' }).click();
  const to = (await playing(page)).at + 1.6;
  await expect(page.locator('#loop-clear')).toHaveAttribute('aria-label', /^Repeating /);
  for (let i = 0; i < 8; i++) {
    await page.waitForTimeout(500);
    const at = (await playing(page)).at;
    expect(at).toBeGreaterThanOrEqual(from - 0.3);
    expect(at).toBeLessThan(to);
  }
  await page.locator('#loop-clear').click();
  await expect(page.getByRole('button', { name: 'Repeat from here' })).toBeVisible();
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
});

test('the keyboard plays, pauses and skips', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await row(page, 'Lesson 3').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await page.locator('#list-heading').click();
  await page.keyboard.press('Space');
  await expect.poll(async () => (await playing(page)).paused).toBe(true);
  const at = (await playing(page)).at;
  await page.keyboard.press('ArrowRight');
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(at + 5);
  await page.keyboard.press('j');
  await expect(page.locator('#entry-body h2')).toHaveText('Lesson 3: At the market');
});

test('the player offers one thing at a time for repeating a stretch', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  // Nothing from the feed's history is greyed where things stay.
  await expect(page.locator('#entries li.done')).toHaveCount(0);
  await page.getByRole('button', { name: /^Play Lesson 1/ }).click();
  await expect(page.getByRole('button', { name: 'Repeat from here' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'to here' })).toBeHidden();
  await expect(page.locator('#loop-clear')).toBeHidden();
  await page.getByRole('button', { name: 'Repeat from here' }).click();
  await expect(page.getByRole('button', { name: 'Repeat from here' })).toBeHidden();
  await expect(page.getByRole('button', { name: 'to here' })).toBeVisible();
  await expect(page.locator('#loop-clear')).toHaveText('Cancel');
});

test('the player opens full, the same on every shelf: what is playing, its notes set plainly, then the controls', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await row(page, 'Lesson 3').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await expect(page.locator('#full-head')).toBeHidden();

  await page.getByRole('button', { name: 'Open the player' }).click();
  await expect(page.locator('body')).toHaveAttribute('data-full', 'working');
  await expect(page.locator('#full-from')).toHaveText('Playing from Keep');
  // It fills the window, and it is still playing.
  const box = await page.locator('#player').boundingBox();
  expect(box.width).toBe(page.viewportSize().width);
  expect(box.height).toBe(page.viewportSize().height);
  expect((await playing(page)).paused).toBe(false);
  // In a wide window it is as wide as an entry's page, not a phone's width.
  expect((await page.locator('#now-notes').boundingBox()).width).toBeGreaterThan(550);
  expect((await page.locator('#bar').boundingBox()).width).toBeGreaterThan(500);
  // The notes are there as on the entry's own page, with no box round
  // them, and there is no second layout to swap to.
  await expect(page.locator('#now-notes .words')).toHaveText('Notes for lesson 3.');
  expect(await page.locator('#now-notes').evaluate((el) => getComputedStyle(el).backgroundColor)).toBe('rgba(0, 0, 0, 0)');
  // It is laid out as the entry's own page is: where it is from, the title, its shelf.
  await expect(page.locator('#now-notes .meta')).toContainText('Arabic in Ten Minutes');
  await expect(page.locator('#now-notes h2')).toHaveText('Lesson 3: At the market');
  await expect(page.locator('#now-notes .on-shelf')).toHaveText('Keep shelf');
  await expect(page.locator('#full-head button')).toHaveCount(1);
  await expect(page.locator('#slower')).toBeVisible();

  // What is kept from it is listed above the notes, and plays from there.
  await expect(page.locator('#now-notes .kept-from')).toHaveCount(0);
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(3.2);
  await page.locator('#clip-quick').click();
  await expect(page.locator('#now-notes .kept-from h3')).toHaveText('Kept from this · 1');
  await expect(page.locator('#now-notes .kept-from li .meta')).toHaveText(/^0:00 to 0:0\d$/);

  // The same controls as the small player, not a second set.
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
  expect((await playing(page)).paused).toBe(true);

  await page.keyboard.press('Escape');
  await expect(page.locator('body')).not.toHaveAttribute('data-full');
  await expect(page.locator('#entries')).toBeVisible();
  expect((await page.locator('#player').boundingBox()).height).toBeLessThan(200);
});

test('on Study the player opens for working: notes on screen, slower and faster, the repeat marked', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await page.setViewportSize({ width: 390, height: 780 });
  await page.goto(device.url);
  await page.locator('#home .bar', { hasText: 'Study' }).click();
  await row(page, 'Lesson 1').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.5);
  await page.getByRole('button', { name: 'Open the player' }).click();
  await expect(page.locator('body')).toHaveAttribute('data-full', 'working');
  await expect(page.locator('#now-notes .words')).toHaveText('Notes for lesson 1.');
  // The phone's way back closes the player and stays on the list.
  await page.goBack();
  // At rest its tools are spread evenly: the middle one sits in the middle.
  const [first, mid, last] = await Promise.all(['speed', 'loop-from', 'clip-quick'].map((id) => page.locator(`#${id}`).boundingBox()));
  expect(Math.abs((mid.x - (first.x + first.width)) - (last.x - (mid.x + mid.width)))).toBeLessThan(2);
  await page.getByRole('button', { name: 'Open the player' }).click();
  await page.goBack();
  await expect(page.locator('body')).not.toHaveAttribute('data-full');
  await expect(page.locator('#list')).toBeVisible();
  await page.getByRole('button', { name: 'Open the player' }).click();
  await expect(page.locator('body')).toHaveAttribute('data-full', 'working');
  // Nothing spills off a phone's screen.
  expect(await page.evaluate(() => document.getElementById('player').scrollWidth <= window.innerWidth)).toBe(true);
  for (const id of ['play', 'bar', 'speed', 'slower', 'loop-from']) {
    const b = await page.locator(`#${id}`).boundingBox();
    expect(b.y + b.height, id).toBeLessThanOrEqual(780);
  }

  // Opened full, the speed sits beside the buttons that play, on paper,
  // and the rest is one row under them.
  await expect(page.locator('#player .controls #speed')).toBeVisible();
  expect(await page.locator('#player').evaluate((el) => getComputedStyle(el).backgroundImage)).toBe('none');
  const tools = await Promise.all(['sleep-place', 'loop-from', 'clip-quick', 'line-open'].map((id) => page.locator(`#${id}`).boundingBox()));
  expect(new Set(tools.map((b) => Math.round(b.y))).size).toBe(1);
  expect(tools[0].y).toBeGreaterThan((await page.locator('#play').boundingBox()).y);
  // In that order, left to right.
  expect(tools.map((b) => b.x)).toEqual([...tools.map((b) => b.x)].sort((a, b) => a - b));
  // Each word sits in the middle of its place, Sleep's too.
  const word = await page.locator('#sleep-word').boundingBox();
  expect(Math.abs(word.x + word.width / 2 - (tools[0].x + tools[0].width / 2))).toBeLessThan(1.5);

  await page.getByRole('button', { name: 'Slower' }).click();
  await expect.poll(async () => (await playing(page)).rate).toBe(0.7);
  await expect(page.locator('#speed')).toHaveValue('0.7');
  await page.getByRole('button', { name: 'Faster' }).click();
  await page.getByRole('button', { name: 'Faster' }).click();
  await expect.poll(async () => (await playing(page)).rate).toBe(0.9);
  await expect.poll(async () => (await device.call('overview')).shelves.find((s) => s.id === 'study').settings.speed).toBe(0.9);

  // A stretch to repeat is marked on the line.
  await page.getByRole('button', { name: 'Repeat from here' }).click();
  await page.waitForTimeout(900);
  await page.getByRole('button', { name: 'to here' }).click();
  await expect(page.locator('#loop-clear')).toHaveAttribute('aria-label', /^Repeating /);
  const band = await page.locator('#bar').evaluate((el) => [parseFloat(el.style.getPropertyValue('--from')), parseFloat(el.style.getPropertyValue('--to'))]);
  expect(band[1]).toBeGreaterThan(band[0]);

  await page.getByRole('button', { name: 'Pause', exact: true }).click();
});

test('the skip buttons say how far they go on this shelf', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await row(page, 'Lesson 1').getByRole('button', { name: /^Play/ }).click();
  await expect(page.locator('#skip-back .n')).toHaveText('5');
  await expect(page.locator('#skip-forward .n')).toHaveText('10');
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
});

test('sleep stops the playing after a while, and says how long is left', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await row(page, 'Lesson 3').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await page.getByRole('button', { name: 'Open the player' }).click();
  const sleep = page.getByLabel('Sleep');
  await expect(sleep.locator('option:checked')).toHaveText('Sleep');

  await sleep.selectOption('15');
  await expect(sleep.locator('option:checked')).toHaveText(/^Stops in 14:5\d$/);
  expect((await playing(page)).paused).toBe(false);
  // Changed to do not stop: it plays on, as loud as before.
  await sleep.selectOption('');
  await expect(sleep.locator('option:checked')).toHaveText('Sleep');

  // Set again, and the quarter of an hour passes.
  await sleep.selectOption('15');
  await page.evaluate(() => { const real = Date.now; Date.now = () => real() + 15 * 60000 - 3000; });
  await expect(sleep.locator('option:checked')).toHaveText(/^Stops in 0:0[0-3]$/);
  await expect.poll(() => page.evaluate(() => document.getElementById('audio').volume)).toBeLessThan(0.6);
  await expect.poll(async () => (await playing(page)).paused, { timeout: 8000 }).toBe(true);
  // It is forgotten once it has stopped, the sound is back, and the place was kept.
  await expect(sleep.locator('option:checked')).toHaveText('Sleep');
  expect(await page.evaluate(() => document.getElementById('audio').volume)).toBe(1);
  await expect.poll(async () => (await device.entries({ shelf: 'keep' })).find((e) => e.title.startsWith('Lesson 3')).position).toBeGreaterThan(0.3);
  await page.getByRole('button', { name: 'Play', exact: true }).click();
  await page.waitForTimeout(600);
  expect((await playing(page)).paused).toBe(false);
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
});

test('sleep at the end of this episode stops there, even where the shelf plays it again', async ({ page, device }) => {
  await device.follow(device.podcast, 'study'); // Study plays an episode again when it ends
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await row(page, 'Lesson 1').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await page.getByRole('button', { name: 'Open the player' }).click();
  await page.getByLabel('Sleep').selectOption('end');
  await expect(page.getByLabel('Sleep').locator('option:checked')).toHaveText('Stops at the end');
  // Under the button there is a word, not the sentence: found in use,
  // the sentence ran into what stands beside it on a phone.
  await page.setViewportSize(PHONE);
  await expect(page.locator('#sleep-word')).toHaveText('At end');
  const [word, place, beside] = await Promise.all(['sleep-word', 'sleep-place', 'loop-from'].map((id) => page.locator(`#${id}`).boundingBox()));
  expect(word.x).toBeGreaterThanOrEqual(place.x);
  expect(word.x + word.width).toBeLessThanOrEqual(Math.min(place.x + place.width, beside.x) + 0.5);
  await page.getByLabel('Sleep').selectOption('15');
  await expect(page.locator('#sleep-word')).toHaveText(/^14:5\d$/);
  await page.getByLabel('Sleep').selectOption('end');
  await page.setViewportSize(WIDE);
  await page.evaluate(() => { document.getElementById('audio').currentTime = 19; });
  await expect.poll(async () => (await playing(page)).ended, { timeout: 8000 }).toBe(true);
  await page.waitForTimeout(800);
  expect((await playing(page)).paused).toBe(true);
  await expect(page.getByLabel('Sleep').locator('option:checked')).toHaveText('Sleep');
});

test('the docked player: one control marks and repeats a stretch, a clip can be taken back, and the page leaves play to the player', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await page.locator('#entries').getByText('Lesson 1: The alphabet').click();
  // Not in the player yet: the page has the way to play it.
  const pagePlay = page.locator('#entry-body .actions .primary');
  await expect(pagePlay).toHaveText('Play');
  await pagePlay.click();
  // Now it is: the player's own button is the only one.
  await expect(pagePlay).toHaveCount(0);
  await expect(page.locator('#player').getByRole('button', { name: 'Pause', exact: true })).toBeVisible();
  await expect(page.locator('#entry-body .on-shelf')).toHaveText('Study shelf');

  // Off, the start marked, repeating: the one place says which.
  await expect(page.locator('#loop-from')).toHaveText('A–B');
  await expect(page.locator('#mark-a')).toBeHidden();
  await page.locator('#loop-from').click();
  await expect(page.locator('#loop-to')).toHaveText(/^A 0:0\d → B$/);
  await expect(page.locator('#mark-a')).toBeVisible();
  await expect(page.locator('#mark-b')).toBeHidden();
  await page.waitForTimeout(1200);
  await page.locator('#loop-to').click();
  await expect(page.locator('#loop-clear')).toHaveText(/^0:0\d–0:0\d$/);
  await expect(page.locator('#mark-b')).toBeVisible();
  await page.locator('#loop-clear').click();
  await expect(page.locator('#loop-from')).toBeVisible();
  await expect(page.locator('#mark-a')).toBeHidden();

  // The last half minute is kept in one press, said in the player, and can be taken back.
  await expect.poll(() => page.evaluate(() => document.getElementById('audio').currentTime)).toBeGreaterThan(3.2);
  await page.locator('#clip-quick').click();
  await expect(page.locator('#clip-toast span')).toHaveText(/^Kept 0:00 to 0:0\d in the scrapbook\.$/);
  expect((await device.call('clips')).clips.length).toBe(1);
  await page.getByRole('button', { name: 'Undo' }).click();
  await expect(page.locator('#clip-toast')).toBeHidden();
  await expect(page.locator('#notice')).toHaveText('Taken back out of the scrapbook.');
  expect((await device.call('clips')).clips.length).toBe(0);
  await page.locator('#player').getByRole('button', { name: 'Pause', exact: true }).click();
});

test('a shelf can play the next of the feed when one ends, whatever list is on show', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await device.call('shelf_set', { shelf: 'study', setting: 'repeat', value: 'feed' });
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await row(page, 'Lesson 1').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  // Another shelf is looked at meanwhile: the one playing still knows what is next.
  await page.locator('#shelf-list .shelf', { hasText: 'News' }).click();
  await page.evaluate(() => { document.getElementById('audio').currentTime = 19; });
  await expect(page.locator('#now-title')).toHaveText('Lesson 2: Greetings', { timeout: 8000 });
  await expect.poll(async () => { const p = await playing(page); return !p.paused && p.at < 5; }).toBe(true);
  // The last of the feed has nothing after it, and playing stops.
  await page.evaluate(() => { document.getElementById('audio').currentTime = 19; });
  await expect(page.locator('#now-title')).toHaveText('Lesson 3: At the market', { timeout: 8000 });
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await page.evaluate(() => { document.getElementById('audio').currentTime = 19; });
  await expect.poll(async () => (await playing(page)).ended, { timeout: 8000 }).toBe(true);
  await page.waitForTimeout(800);
  expect((await playing(page)).paused).toBe(true);
  await expect(page.locator('#now-title')).toHaveText('Lesson 3: At the market');
});

test('the shelf settings offer the next of its feed for when one ends', async ({ page, device }) => {
  await device.follow(device.podcast, 'keep');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Keep' }).click();
  await page.getByRole('button', { name: 'Shelf settings' }).click();
  const choice = page.locator('dialog label', { hasText: 'When one ends' }).locator('select');
  await expect(choice.locator('option')).toHaveText(['stop', 'play it again', 'play the next of its feed', 'play the next on the shelf']);
  await choice.selectOption('feed');
  await expect.poll(async () => (await device.call('overview')).shelves.find((s) => s.id === 'keep').settings.repeat).toBe('feed');
});

test('sleep after the next episode lets one more play and stops at its end', async ({ page, device }) => {
  await device.follow(device.podcast, 'study');
  await device.call('shelf_set', { shelf: 'study', setting: 'repeat', value: 'feed' });
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await row(page, 'Lesson 1').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await page.getByRole('button', { name: 'Open the player' }).click();
  const sleep = page.getByLabel('Sleep');
  // The choices are short, under the one heading.
  await expect(sleep.locator('optgroup')).toHaveAttribute('label', 'Stop playing after');
  await expect(sleep.locator('option[value^="end"]')).toHaveText(['This episode', 'The next episode', '2 more episodes']);
  await sleep.selectOption('end3');
  await expect(sleep.locator('option:checked')).toHaveText('Stops after 2 more');
  await expect(page.locator('#sleep-word')).toHaveText('2 more');
  await sleep.selectOption('end2');
  await expect(sleep.locator('option:checked')).toHaveText('Stops after the next');
  await expect(page.locator('#sleep-word')).toHaveText('Next');

  // This one ends: the next plays, and there is now only it to go.
  await page.evaluate(() => { document.getElementById('audio').currentTime = 19; });
  await expect(page.locator('#now-title')).toHaveText('Lesson 2: Greetings', { timeout: 8000 });
  await expect(sleep.locator('option:checked')).toHaveText('Stops at the end');
  await expect(page.locator('#sleep-word')).toHaveText('At end');
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  // It ends: playing stops, though the feed has another, and the sleep is forgotten.
  await page.evaluate(() => { document.getElementById('audio').currentTime = 19; });
  await expect.poll(async () => (await playing(page)).ended, { timeout: 8000 }).toBe(true);
  await page.waitForTimeout(800);
  expect((await playing(page)).paused).toBe(true);
  await expect(page.locator('#now-title')).toHaveText('Lesson 2: Greetings');
  await expect(sleep.locator('option:checked')).toHaveText('Sleep');
});

test('sleep by episodes is forgotten where nothing would have played next', async ({ page, device }) => {
  await device.follow(device.podcast); // News stops when one ends
  await page.goto(device.url);
  await row(page, 'Lesson 3').getByRole('button', { name: /^Play/ }).click();
  await expect.poll(async () => (await playing(page)).at).toBeGreaterThan(0.3);
  await page.getByRole('button', { name: 'Open the player' }).click();
  await page.getByLabel('Sleep').selectOption('end3');
  await page.evaluate(() => { document.getElementById('audio').currentTime = 19; });
  await expect.poll(async () => (await playing(page)).ended, { timeout: 8000 }).toBe(true);
  await expect(page.getByLabel('Sleep').locator('option:checked')).toHaveText('Sleep');
});
