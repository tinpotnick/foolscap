// The phone's player is a service the page talks to (phone-audio.js).
// Here something stands in for it, so that what the page does with what
// it is told can be tested.
import { test, expect } from './helpers.js';

// A service that plays ten-minute episodes, by the clock.
const service = () => {
  const s = { connected: true, key: '', at: 0, since: 0, playing: false, gone: false };
  const where = () => (s.playing ? s.at + (Date.now() - s.since) : s.at);
  const state = () => (s.gone ? { connected: false } : {
    connected: true, key: s.key, position: Math.round(where()), duration: s.key ? 600000 : -1,
    playing: s.playing, wantsToPlay: s.playing, stage: s.key ? 'ready' : 'idle', speed: 1, rounds: 0,
  });
  window.fakeService = s;
  window.fakeService.pauseAt = (ms) => { s.at = ms; s.playing = false; };
  window.foolscapPlayerAsk = async (command, args = {}) => {
    if (s.gone) return command === 'left' ? {} : state();
    if (command === 'load') Object.assign(s, { key: args.key, at: args.position ?? 0, since: Date.now(), playing: true });
    if (command === 'play') Object.assign(s, { since: Date.now(), playing: true });
    if (command === 'pause') Object.assign(s, { at: where(), playing: false });
    if (command === 'seek') Object.assign(s, { at: args.position, since: Date.now() });
    if (command === 'after') s.after = JSON.parse(args.list).map((item) => item.title);
    if (command === 'left') { const left = s.left ?? {}; s.left = null; return left; }
    return state();
  };
};

const position = async (device, title) => (await device.entries({ shelf: 'study' })).find((e) => e.title.startsWith(title)).position;

test('stopped part way on the phone with the app out of sight, an episode is not recorded as heard to its end', async ({ page, device }) => {
  // Found in use: stopped midway, another played, and the first was back at its beginning.
  await page.addInitScript(service);
  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await page.getByRole('button', { name: /^Play Lesson 1/ }).click();
  await expect.poll(() => page.evaluate(() => window.fakeService.key)).not.toBe('');
  await expect.poll(() => page.evaluate(() => window.foolscapAudio.duration)).toBe(600);

  // The screen goes off and the page is not run. Two minutes in it is
  // stopped from the headphones. An hour later the app is looked at again.
  await page.evaluate(() => {
    window.fakeService.pauseAt(120000);
    window.foolscapAudio.heard -= 3600 * 1000;
  });
  // The page has not been told yet, and another is played at once.
  await page.getByRole('button', { name: /^Play Lesson 2/ }).click();
  await expect.poll(() => page.evaluate(() => window.fakeService.at)).toBe(0);
  expect(await position(device, 'Lesson 1')).toBe(120);

  // Lesson 2 plays; the service is stopped by the phone and is gone when
  // the page is next run, long after. Where it had got to is not made up.
  await page.evaluate(() => {
    window.fakeService.gone = true;
    window.foolscapAudio.heard -= 3600 * 1000;
  });
  await page.getByRole('button', { name: /^Play Lesson 3/ }).click();
  await expect.poll(() => page.evaluate(() => document.querySelector('#player .title, #now-title')?.textContent ?? '')).toContain('Lesson 3');
  expect(await position(device, 'Lesson 2')).toBeLessThan(60);
});

test('the phone stops the player overnight, and play still plays, from where it was', async ({ page, device }) => {
  // Found in use: at night nothing would play until the app was shut and started again.
  await page.addInitScript(service);
  await device.follow(device.podcast, 'study');
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await page.getByRole('button', { name: /^Play Lesson 1/ }).click();
  await expect.poll(() => page.evaluate(() => window.fakeService.key)).not.toBe('');
  const key = await page.evaluate(() => window.fakeService.key);
  await page.evaluate(() => window.fakeService.pauseAt(200000));
  await page.evaluate(() => window.foolscapAudio.sync());
  await expect(page.locator('#player').getByRole('button', { name: 'Play', exact: true })).toBeVisible();

  // Hours pass. The player's process is stopped; reached again, it holds nothing.
  await page.evaluate(() => Object.assign(window.fakeService, { key: '', at: 0, playing: false }));
  await page.evaluate(() => window.foolscapAudio.sync());
  await page.locator('#player').getByRole('button', { name: 'Play', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.fakeService.key)).toBe(key);
  expect(await page.evaluate(() => window.fakeService.playing)).toBe(true);
  expect(await page.evaluate(() => window.fakeService.at)).toBe(200000);
});

test('what is chosen from a car is taken up by the app, and the one it replaced keeps its place', async ({ page, device }) => {
  await page.addInitScript(service);
  await device.follow(device.podcast, 'study');
  const keys = Object.fromEntries((await device.entries({ shelf: 'study' })).map((e) => [e.title.split(':')[0].trim(), e.key]));
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await page.getByRole('button', { name: /^Play Lesson 1/ }).click();
  await expect.poll(() => page.evaluate(() => window.fakeService.key)).toBe(keys['Lesson 1']);

  // Three minutes into Lesson 1, Lesson 3 is chosen on the car's screen.
  // The player notes where Lesson 1 had got to, and says what it is on now.
  await page.evaluate(([one, three]) => {
    const s = window.fakeService;
    s.left = { key: three, position: 0, done: [], parted: [{ key: one, position: 180000 }] };
    Object.assign(s, { key: three, at: 0, since: Date.now(), playing: true });
    window.foolscapPlayer({ connected: true, key: three, position: 0, duration: 600000, playing: true, wantsToPlay: true, stage: 'ready', speed: 1, rounds: 0 });
  }, [keys['Lesson 1'], keys['Lesson 3']]);

  await expect(page.locator('#player')).toContainText('Lesson 3');
  await expect.poll(() => position(device, 'Lesson 1')).toBe(180);
  // And it is the app's to stop, as if it had been started here.
  await page.locator('#player').getByRole('button', { name: 'Pause', exact: true }).click();
  await expect.poll(() => page.evaluate(() => window.fakeService.playing)).toBe(false);
});

test('the phone\'s player is told the next of the feed ahead of time, and no more than sleep leaves to go', async ({ page, device }) => {
  // It goes on by itself with the app closed, so what it is given is where it stops.
  await page.addInitScript(service);
  await device.follow(device.podcast, 'study');
  await device.call('shelf_set', { shelf: 'study', setting: 'repeat', value: 'feed' });
  await page.goto(device.url);
  await page.locator('#shelf-list .shelf', { hasText: 'Study' }).click();
  await page.getByRole('button', { name: /^Play Lesson 1/ }).click();
  const told = () => page.evaluate(() => window.fakeService.after);
  await expect.poll(told).toEqual(['Lesson 2: Greetings', 'Lesson 3: At the market']);
  await page.getByRole('button', { name: 'Open the player' }).click();
  await page.getByLabel('Sleep').selectOption('end2');
  await expect.poll(told).toEqual(['Lesson 2: Greetings']);
  await page.getByLabel('Sleep').selectOption('end');
  await expect.poll(told).toEqual([]);
  await page.getByLabel('Sleep').selectOption('');
  await expect.poll(told).toEqual(['Lesson 2: Greetings', 'Lesson 3: At the market']);
});
