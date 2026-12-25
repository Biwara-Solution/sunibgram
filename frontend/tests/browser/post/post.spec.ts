import { expect, test } from '@playwright/test';
import { signIn, unique } from '../people.ts';

test('a post gets a like and a reply, and its author sees both', async ({ browser }) => {
  const text = unique('Browser post');
  const answer = unique('Browser reply');
  const [devin, bella] = await Promise.all([signIn(browser, 'devin'), signIn(browser, 'bella')]);

  await devin.getByRole('button', { name: 'New post', exact: true }).first().click();
  await devin.getByRole('combobox', { name: 'Your post' }).fill(text);
  await devin.getByRole('dialog').getByRole('button', { name: 'Post', exact: true }).click();
  await devin.locator('[data-sonner-toast]').getByRole('button').click();
  await devin.waitForURL('**/thread/*');

  await bella.goto(devin.url());
  const post = bella.locator('article', { hasText: text });
  await post.getByRole('button', { name: 'Like, 0' }).click();
  await expect(post.getByRole('button', { name: 'Like, 1' })).toBeVisible();
  await bella.getByRole('combobox', { name: 'Your reply' }).fill(answer);
  await bella.locator('main').getByRole('button', { name: 'Post', exact: true }).click();
  await expect(bella.locator('article', { hasText: answer })).toBeVisible();

  await devin.reload();
  const own = devin.locator('article', { hasText: text });
  await expect(own.getByRole('button', { name: 'Like, 1' })).toBeVisible();
  await expect(own.getByRole('button', { name: 'Reply, 1' })).toBeVisible();
  await expect(devin.locator('article', { hasText: answer })).toBeVisible();
});

test('a 24-hour post is sent without an error on the page', async ({ browser }) => {
  const page = await signIn(browser, 'devin');
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(error.message));
  await page.evaluate(() => localStorage.setItem('day-post-explained', 'yes'));
  await page.getByRole('button', { name: 'New post', exact: true }).first().click();
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('combobox', { name: 'Your post' }).fill(unique('Browser day post'));
  await dialog.getByRole('button', { name: /24 hours/ }).click();
  await dialog.getByRole('button', { name: 'Post', exact: true }).click();
  await expect(page.locator('[data-sonner-toast]')).toBeVisible();
  await expect(dialog).toBeHidden();
  expect(errors).toEqual([]);
});

test('a reply that is being written stays when more replies do not load', async ({ browser }) => {
  const text = unique('Browser long talk');
  const page = await signIn(browser, 'devin');
  await page.getByRole('button', { name: 'New post', exact: true }).first().click();
  await page.getByRole('combobox', { name: 'Your post' }).fill(text);
  await page.getByRole('dialog').getByRole('button', { name: 'Post', exact: true }).click();
  await page.locator('[data-sonner-toast]').getByRole('button').click();
  await page.waitForURL('**/thread/*');

  // The first page says that there is more, and that page fails once the reply is written.
  let written = () => {};
  const isWritten = new Promise<void>((resolve) => (written = resolve));
  await page.route('**/api/threads/*/chain*', async (route) => {
    if (new URL(route.request().url()).searchParams.has('cursor')) {
      await isWritten;
      return route.fulfill({ status: 500, json: { code: 'server_error' } });
    }
    const response = await route.fetch();
    const body = await response.json();
    await route.fulfill({ response, json: { ...body, meta: { ...body.meta, next_cursor: 'more' } } });
  });
  await page.reload();
  const reply = page.getByRole('combobox', { name: 'Your reply' });
  await reply.fill('Half a sentence');
  written();
  await expect(page.getByText("Couldn't load more.")).toBeVisible({ timeout: 20_000 });
  await expect(page.locator('article', { hasText: text })).toBeVisible();
  await expect(reply).toHaveValue('Half a sentence');
});

test('a photo is stored without the place where it was taken', async ({ browser }) => {
  const page = await signIn(browser, 'devin');
  const drawn = await page.evaluate(() => {
    const canvas = Object.assign(document.createElement('canvas'), { width: 400, height: 300 });
    canvas.getContext('2d')!.fillRect(0, 0, 200, 300);
    return canvas.toDataURL('image/jpeg').split(',')[1];
  });
  const jpeg = Buffer.from(drawn, 'base64');
  // What a camera writes: a part for its notes, right after the two bytes that start the file.
  const notes = Buffer.from('Exif\0\0GPS -6.2018 106.7816');
  const head = Buffer.from([0xff, 0xe1, 0, notes.length + 2]);
  const buffer = Buffer.concat([jpeg.subarray(0, 2), head, notes, jpeg.subarray(2)]);

  await page.getByRole('button', { name: 'New post', exact: true }).first().click();
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('combobox', { name: 'Your post' }).fill(unique('Browser photo'));
  await dialog.locator('input[type=file]').setInputFiles({ name: 'here.jpg', mimeType: 'image/jpeg', buffer });
  await dialog.getByRole('button', { name: 'Post', exact: true }).click();
  await page.locator('[data-sonner-toast]').getByRole('button').click();
  await page.waitForURL('**/thread/*');
  const address = await page.locator('.open-post .post-media img').first().getAttribute('src');
  const stored = Buffer.from(await (await page.request.get(address!)).body());
  expect(stored.length).toBeGreaterThan(500);
  expect(stored.includes('Exif')).toBe(false);
  expect(stored.includes('GPS')).toBe(false);
});
