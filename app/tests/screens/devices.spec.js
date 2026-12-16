// Keeping devices in step (SPEC.md §8): a code shown on one, read on the other.
import { test, expect, another } from './helpers.js';

const open = async (page) => {
  await page.getByRole('button', { name: 'More', exact: true }).click();
  await page.getByRole('button', { name: 'Your devices…' }).click();
  await expect(page.locator('.sheet h3')).toHaveText('Your devices');
};

test('a code shown on one device and pasted into another keeps the two in step', async ({ page, device, context }) => {
  const second = await another(device);
  try {
    // The computer follows a podcast; the other device a blog.
    await device.follow(device.podcast, 'study');
    await second.follow(device.blog, 'keep');

    await page.goto(device.url);
    await open(page);
    await expect(page.locator('.sheet .peers li')).toHaveCount(0);
    await page.locator('#pair-show').click();
    await expect(page.locator('#pair-code svg path')).toHaveAttribute('d', /M\d+ \d+h1v1h-1z/);
    const link = await page.locator('#pair-link').inputValue();
    expect(link).toMatch(/^foolscap:\/\/pair\?k=[0-9a-f]{64}&t=[0-9a-f]+&a=127\.0\.0\.1&p=\d+&d=[0-9a-f]+&n=/);

    // On the other device: a wrong line first, then the right one.
    const there = await context.newPage();
    await there.goto(second.url);
    await open(there);
    await there.locator('#pair-read').click();
    await there.locator('#pair-paste').fill('https://example.org/');
    await there.getByRole('button', { name: 'Keep in step' }).click();
    await expect(there.locator('.sheet .problem')).toContainText('That is not a Foolscap pairing code');
    await there.locator('#pair-paste').fill(link);
    await there.getByRole('button', { name: 'Keep in step' }).click();
    await expect(there.locator('#notice')).toContainText('Now syncing with');
    await expect(there.locator('.sheet .peers li')).toHaveCount(1);
    await expect(there.locator('.sheet .peers li .says')).toHaveText('synced just now');

    // The first device says who joined, and each now follows both.
    await expect(page.locator('#notice')).toContainText('has joined.');
    await expect(page.locator('.sheet .peers li')).toHaveCount(1);
    const followed = async (d) => (await d.call('overview')).shelves.flatMap((s) => s.feeds.map((f) => `${s.id} ${f.address}`)).sort();
    const both = [`keep ${device.blog}`, `study ${device.podcast}`];
    expect(await followed(device)).toEqual(both);
    expect(await followed(second)).toEqual(both);
    // What came from the other is fetched here, without being asked.
    await expect.poll(async () => (await device.entries({ shelf: 'keep' })).length).toBeGreaterThan(0);

    // A lesson finished on the second is finished on the first once they meet.
    const [lesson] = await second.entries({ shelf: 'study' });
    await second.call('done', { key: lesson.key });
    // Found in use: a complaint from an earlier try stayed at the top after a good sync.
    await there.evaluate(() => { const n = document.getElementById('notice'); n.textContent = 'It could not be found.'; n.hidden = false; });
    await there.locator('.peers .sync-now').click();
    await expect(there.locator('#notice')).toHaveText(/^Synced with /);
    await expect.poll(async () => (await device.entries({ shelf: 'study', everything: true })).find((e) => e.key === lesson.key)?.done).toBe(true);

    // The first waits to be called, so it has nothing to press but Remove, and says why.
    await expect(page.locator('.peers .sync-now')).toHaveCount(0);
    await expect(page.locator('.peers li .says')).toContainText('It syncs whenever Foolscap is open on it.');

    // Removed on the first: the second is turned away, and told where it stands.
    await page.locator('.peers .remove').click();
    await expect(page.locator('#notice')).toContainText('was removed.');
    await expect(page.locator('.sheet .peers li')).toHaveCount(0);
    await there.locator('.peers .sync-now').click();
    // Why is said on the device's own row, and only there.
    await expect(there.locator('.peers li.failing .says')).toContainText('no longer syncs with it');
    await expect(there.locator('#notice')).toBeHidden();
    // The code it joined by is spent; a new code lets it back in.
    await page.locator('#pair-show').click();
    const again = await page.locator('#pair-link').inputValue();
    expect(again).not.toBe(link);
    await there.locator('#pair-read').click();
    await there.locator('#pair-paste').fill(again);
    await there.getByRole('button', { name: 'Keep in step' }).click();
    await expect(there.locator('#notice')).toContainText('Now syncing with');
    await expect(page.locator('.sheet .peers li')).toHaveCount(1);

    // Removed on the second, the only device it had: it keeps what it has and syncs with nobody.
    await there.locator('.peers .remove').click();
    await expect(there.locator('#notice')).toContainText('What is on each device stays on it.');
    await expect(there.locator('.sheet .peers li')).toHaveCount(0);
    expect((await second.call('devices')).peers).toEqual([]);
    expect(await followed(second)).toEqual(both);
  } finally {
    second.child.kill();
  }
});

test('a code read by the phone’s camera opens the app, which asks before it joins', async ({ page, device }) => {
  await page.goto(device.url);
  const key = 'ab'.repeat(32);
  await page.evaluate((link) => window.foolscapOpen(link), `foolscap://pair?k=${key}&a=127.0.0.1&p=9&d=0123456789abcdef&n=Desk%20upstairs`);
  await expect(page.locator('.sheet h3')).toHaveText('Keep in step with Desk upstairs?');
  // Nothing has been joined by opening it.
  expect((await device.call('devices')).paired).toBe(false);
  // Yes, but nobody is there: it says so, and nothing is changed.
  await page.locator('#pair-yes').click();
  await expect(page.locator('.sheet .problem')).toContainText('Desk upstairs was not reached, so nothing was changed.');
  expect((await device.call('devices')).paired).toBe(false);
});

test('on a phone the code is scanned in the app, and what is scanned is asked about', async ({ page, device }) => {
  // The phone's own side stands behind window.FoolscapDevice; here something stands in for it.
  await page.addInitScript(() => {
    window.FoolscapDevice = { top: () => 0, bottom: () => 0, link: () => null, scan: () => { window.scans = (window.scans ?? 0) + 1; } };
  });
  await page.goto(device.url);
  await page.evaluate(() => document.getElementById('devices-open').click());
  await expect(page.locator('#pair-scan b')).toHaveText('Scan the code');
  await page.locator('#pair-scan').click();
  expect(await page.evaluate(() => window.scans)).toBe(1);
  // Something else was scanned: it says so, and nothing is asked.
  await page.evaluate(() => window.foolscapScanned('https://example.org/menu'));
  await expect(page.locator('#notice')).toContainText('That is not a Foolscap code.');
  await expect(page.locator('.sheet h3')).toHaveText('Your devices');
  // They came back without scanning: nothing happens.
  await page.evaluate(() => window.foolscapScanned(null));
  await expect(page.locator('.sheet h3')).toHaveText('Your devices');
  // The code itself: asked about, not joined.
  await page.evaluate((link) => window.foolscapScanned(link), `foolscap://pair?k=${'cd'.repeat(32)}&a=127.0.0.1&p=9&d=0123456789abcdef&n=Desk`);
  await expect(page.locator('.sheet h3')).toHaveText('Keep in step with Desk?');
  expect((await device.call('devices')).paired).toBe(false);
});

test('a phone that has not let the app reach the wi-fi says so, and what to do', async ({ page, device }) => {
  // Found in use: a new phone turned the call away without a word, and pairing only said the computer was not reached.
  await page.addInitScript(() => {
    window.FoolscapDevice = { top: () => 0, bottom: () => 0, link: () => null, network: () => setTimeout(() => window.foolscapNetwork(window.leave === true), 10) };
  });
  await page.goto(device.url);
  await page.evaluate((link) => window.foolscapOpen(link), `foolscap://pair?k=${'ef'.repeat(32)}&a=127.0.0.1&p=9&d=0123456789abcdef&n=Desk`);
  await page.locator('#pair-yes').click();
  await expect(page.locator('.sheet .problem')).toContainText('has not let Foolscap reach other devices on your wi-fi');
  await expect(page.locator('#pair-yes')).toBeEnabled();
  // Leave given: the call is made (and here finds nobody).
  await page.evaluate(() => { window.leave = true; });
  await page.locator('#pair-yes').click();
  await expect(page.locator('.sheet .problem')).toContainText('Desk was not reached');
});
