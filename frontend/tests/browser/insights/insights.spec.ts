import { expect, test } from '@playwright/test';
import { signIn, unique } from '../people.ts';

test('a post shows its numbers to its author only', async ({ browser }) => {
  const text = unique('Browser numbers');
  const [devin, bella] = await Promise.all([signIn(browser, 'devin'), signIn(browser, 'bella')]);
  await devin.getByRole('button', { name: 'New post', exact: true }).first().click();
  await devin.getByRole('combobox', { name: 'Your post' }).fill(text);
  await devin.getByRole('dialog').getByRole('button', { name: 'Post', exact: true }).click();
  await devin.locator('[data-sonner-toast]').getByRole('button').click();
  await devin.waitForURL('**/thread/*');
  const numbers = devin.url().replace('/thread/', '/insights/');

  await devin.goto(numbers);
  await expect(devin.locator('article', { hasText: text })).toBeVisible();
  await expect(devin.getByText('Profile visits')).toBeVisible();

  await bella.goto(numbers);
  await expect(bella.getByText('Only the owner can see this')).toBeVisible();
  await bella.goto('/insights/999999999');
  await expect(bella.getByText('This post is gone')).toBeVisible();
});
