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
