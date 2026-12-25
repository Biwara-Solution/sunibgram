import { expect, test } from '@playwright/test';
import { signIn, unique } from '../people.ts';

test('messages between two people arrive without a reload', async ({ browser }) => {
  const first = unique('Browser hello');
  const second = unique('Browser answer');
  const [devin, bella] = await Promise.all([signIn(browser, 'devin'), signIn(browser, 'bella')]);

  await devin.goto('/messages');
  await devin.getByRole('button', { name: 'New message' }).first().click();
  const window = devin.getByRole('dialog');
  await window.getByRole('searchbox').fill('bella');
  await window.getByRole('checkbox', { name: /bella/i }).check();
  await window.getByRole('button', { name: /^Write to bella/ }).click();
  await devin.waitForURL('**/messages?*');
  const field = devin.getByRole('textbox', { name: /^Message / });
  await field.fill(first);
  await field.press('Enter');

  await bella.goto(devin.url());
  await expect(bella.getByRole('log').getByText(first)).toBeVisible();
  const back = bella.getByRole('textbox', { name: /^Message / });
  await back.fill(second);
  await back.press('Enter');
  await expect(devin.getByRole('log').getByText(second)).toBeVisible();
});
