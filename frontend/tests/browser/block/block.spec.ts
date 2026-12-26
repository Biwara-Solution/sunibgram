import { expect, test } from '@playwright/test';
import { signIn } from '../people.ts';

test('two people do not find each other while one blocks the other', async ({ browser }) => {
  const [devin, octa] = await Promise.all([signIn(browser, 'devin'), signIn(browser, 'octa')]);
  const eko = '/explore?q=eko&tab=people';
  await devin.goto(eko);
  await devin.locator('main').getByRole('link', { name: /eko/i }).first().click();
  await devin.waitForURL('**/profile/*');

  await devin.getByRole('button', { name: /^More options for eko/i }).click();
  await devin.getByRole('menuitem', { name: /^Block/ }).click();
  await expect(devin.getByText('You blocked this account')).toBeVisible();
  // The page changes before the server has answered. This message comes after it.
  const message = devin.locator('[data-sonner-toast]');
  await expect(message.filter({ hasText: /Blocked/ })).toBeVisible();
  await devin.goto(eko);
  await expect(devin.getByText('Nothing for "eko"')).toBeVisible();
  await octa.goto(eko);
  await expect(octa.locator('main').getByRole('link', { name: /eko/i }).first()).toBeVisible();

  await devin.goto('/settings/blocked');
  await devin.getByRole('button', { name: /^Unblock/ }).first().click();
  await expect(message.filter({ hasText: /Unblocked/ })).toBeVisible();
  await devin.goto(eko);
  await expect(devin.locator('main').getByRole('link', { name: /eko/i }).first()).toBeVisible();
});
