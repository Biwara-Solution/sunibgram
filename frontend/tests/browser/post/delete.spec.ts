import { expect, test, type Page } from '@playwright/test';
import { signIn, unique } from '../people.ts';

async function write(page: Page, text: string) {
  await page.getByRole('button', { name: 'New post', exact: true }).first().click();
  await page.getByRole('combobox', { name: 'Your post' }).fill(text);
  await page.getByRole('dialog').getByRole('button', { name: 'Post', exact: true }).click();
  await page.locator('[data-sonner-toast]').getByRole('button').click();
  await page.waitForURL('**/thread/*');
}

async function choose(page: Page, text: string, item: string) {
  const post = page.locator('article', { hasText: text });
  await post.getByRole('button', { name: 'More options for this post' }).click();
  await page.locator('.post-menu, [role=menu]').getByText(item, { exact: true }).click();
}

async function deleteIt(page: Page, text: string) {
  await choose(page, text, 'Delete');
  await page.getByRole('button', { name: 'Delete post' }).click();
  await expect(page.locator('[data-sonner-toast]', { hasText: 'Post deleted' })).toBeVisible();
}

test('a deleted post says so and is gone, on its page and in a list', async ({ browser }) => {
  const page = await signIn(browser, 'devin');
  const [first, second] = [unique('Browser delete one'), unique('Browser delete two')];
  await write(page, first);
  await deleteIt(page, first);
  await page.waitForURL((url) => url.pathname === '/');

  await write(page, second);
  await page.goto('/profile');
  await deleteIt(page, second);
  await expect(page.locator('article', { hasText: second })).toHaveCount(0);
});

test('an archived post says so and leaves its page', async ({ browser }) => {
  const page = await signIn(browser, 'devin');
  const text = unique('Browser put away');
  await write(page, text);
  await choose(page, text, 'Archive');
  await expect(page.locator('[data-sonner-toast]', { hasText: 'Post archived' })).toBeVisible();
  await page.waitForURL((url) => url.pathname === '/');
});
