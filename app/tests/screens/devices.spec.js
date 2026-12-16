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
    await expect(page.locator('#pair-leave')).toHaveCount(0);
    await page.locator('#pair-show').click();
    await expect(page.locator('#pair-code svg path')).toHaveAttribute('d', /M\d+ \d+h1v1h-1z/);
    const link = await page.locator('#pair-link').inputValue();
    expect(link).toMatch(/^foolscap:\/\/pair\?k=[0-9a-f]{64}&a=127\.0\.0\.1&p=\d+&d=[0-9a-f]+&n=/);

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
    await expect(there.locator('#notice')).toContainText('Now in step with');
    await expect(there.locator('.sheet .peers li')).toHaveCount(1);
    await expect(there.locator('.sheet .peers li .says')).toHaveText('met just now');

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
    await there.locator('#meet-now').click();
    await expect.poll(async () => (await device.entries({ shelf: 'study', everything: true })).find((e) => e.key === lesson.key)?.done).toBe(true);

    // Stopped on the second: it keeps what it has, and is no longer paired.
    await there.locator('#pair-leave').click();
    await expect(there.locator('#notice')).toContainText('no longer keeps in step');
    await expect(there.locator('#pair-leave')).toHaveCount(0);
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
