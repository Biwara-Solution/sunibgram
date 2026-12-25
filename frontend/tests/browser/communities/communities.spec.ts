import { expect, test } from '@playwright/test';
import { signIn, unique } from '../people.ts';

test('a student asks to join a private community, an admin accepts, and then the posts are there', async ({
  browser,
}) => {
  const [devin, bella] = await Promise.all([signIn(browser, 'devin'), signIn(browser, 'bella')]);
  const name = unique('Browser club');
  const post = unique('Only for members');

  await devin.goto('/communities');
  await devin.getByRole('button', { name: 'Create', exact: true }).first().click();
  const form = devin.getByRole('dialog');
  await form.getByLabel(/^Name/).fill(name);
  await form.getByLabel(/^Category/).selectOption({ index: 1 });
  await form.getByLabel(/What is it for/).fill('A test of the browser');
  await form.getByRole('radio', { name: /^Private/ }).check();
  await form.getByRole('button', { name: 'Create community' }).click();
  await devin.waitForURL(/communities\/\d+/);
  const address = new URL(devin.url()).pathname;
  await devin.getByRole('button', { name: 'Post here' }).first().click();
  await devin.getByRole('combobox', { name: 'Your post' }).fill(post);
  await devin.getByRole('dialog').getByRole('button', { name: 'Post', exact: true }).click();
  await expect(devin.getByRole('article').filter({ hasText: post })).toBeVisible();

  await bella.goto(address);
  await expect(bella.getByText('Members only')).toBeVisible();
  await expect(bella.getByText(post)).toHaveCount(0);
  await bella.getByRole('button', { name: 'Ask to join' }).click();
  await bella.getByRole('button', { name: 'Requested. Cancel?' }).click();
  await bella.getByRole('button', { name: 'Ask to join' }).click();
  await expect(bella.getByRole('button', { name: 'Requested. Cancel?' })).toBeVisible();
  await bella.reload();
  await expect(bella.getByRole('button', { name: 'Requested. Cancel?' })).toBeVisible();

  await devin.goto(address);
  await devin.locator('main').getByRole('link', { name: /^Requests/ }).click();
  await devin.getByRole('button', { name: /^Accept bella/ }).click();
  await expect(devin.getByText('No requests')).toBeVisible();
  await bella.goto(address);
  await expect(bella.getByRole('article').filter({ hasText: post })).toBeVisible();

  await devin.goto(address);
  await devin.getByRole('button', { name: 'Community options' }).click();
  await devin.getByRole('menuitem', { name: 'Delete community' }).click();
  await devin.getByRole('dialog').getByRole('textbox').fill(name);
  await devin.getByRole('dialog').getByRole('button', { name: 'Delete community' }).click();
  await devin.waitForURL('**/communities');
});
