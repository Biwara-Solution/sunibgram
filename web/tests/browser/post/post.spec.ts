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
  await post.getByRole('button', { name: 'Like', exact: true }).click();
  await expect(post.getByRole('button', { name: /^(Like|Unlike), 1/ })).toBeVisible();
  await bella.getByRole('combobox', { name: 'Your reply' }).fill(answer);
  await bella.locator('main').getByRole('button', { name: 'Post', exact: true }).click();
  await expect(bella.locator('article', { hasText: answer })).toBeVisible();

  await devin.reload();
  const own = devin.locator('article', { hasText: text });
  await expect(own.getByRole('button', { name: /^(Like|Unlike), 1/ })).toBeVisible();
  await expect(own.getByRole('button', { name: 'Reply, 1' })).toBeVisible();
  await expect(devin.locator('article', { hasText: answer })).toBeVisible();
});
