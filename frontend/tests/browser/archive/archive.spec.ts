import { expect, test } from '@playwright/test';
import { signIn, unique } from '../people.ts';

test('a post goes to the archive, is found there and comes back', async ({ browser }) => {
  const text = unique('Browser archive');
  const devin = await signIn(browser, 'devin');
  await devin.getByRole('button', { name: 'New post', exact: true }).first().click();
  await devin.getByRole('combobox', { name: 'Your post' }).fill(text);
  await devin.getByRole('dialog').getByRole('button', { name: 'Post', exact: true }).click();
  await devin.locator('[data-sonner-toast]').getByRole('button').click();
  await devin.waitForURL('**/thread/*');
  const post = devin.locator('article', { hasText: text });
  await post.getByRole('button', { name: 'More options for this post' }).click();
  await devin.getByRole('menuitem', { name: 'Archive' }).click();

  await devin.goto('/settings/archive');
  await expect(devin.getByText(text)).toBeVisible();
  await devin.getByRole('button', { name: 'Search your archive' }).click();
  const search = devin.getByRole('searchbox', { name: 'Search your archive' });
  await expect(search).toBeFocused();
  await devin.keyboard.type('nothing like this');
  await expect(devin.getByText('No archived posts found')).toBeVisible();
  await search.fill(text);
  await expect(devin.locator('.archive-row')).toHaveCount(1);
  await devin.getByRole('button', { name: 'Close search' }).click();
  await expect(search).toBeHidden();

  await devin.locator('.archive-row', { hasText: text }).getByRole('button', { name: 'Restore' }).click();
  await devin.locator('[data-sonner-toast]').getByRole('button', { name: 'View' }).click();
  await expect(post).toBeVisible();
});
