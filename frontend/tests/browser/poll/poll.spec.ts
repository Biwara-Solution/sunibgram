import { expect, test } from '@playwright/test';
import { signIn, unique } from '../people.ts';

const photo = Buffer.from(
  'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',
  'base64',
);

test('a poll with photos is written, and a vote shows the result', async ({ browser }) => {
  const question = unique('Browser poll');
  const [devin, bella] = await Promise.all([signIn(browser, 'devin'), signIn(browser, 'bella')]);
  await devin.getByRole('button', { name: 'New post', exact: true }).first().click();
  const window = devin.getByRole('dialog');
  const send = window.getByRole('button', { name: 'Post', exact: true });
  await window.getByRole('combobox', { name: 'Your post' }).fill(question);
  await window.getByRole('button', { name: 'Add a poll' }).click();
  await window.getByLabel('Choice 1', { exact: true }).fill('Tea');
  await expect(window.locator('.error-text')).toBeVisible();
  await window.getByLabel('Choice 2', { exact: true }).fill('Coffee');
  await window.getByRole('button', { name: 'Add a choice' }).click();
  await window.getByRole('button', { name: 'Remove choice 3' }).click();
  for (const choice of [1, 2]) {
    await window.getByLabel(`Add a photo to choice ${choice}`).setInputFiles({
      name: 'photo.png',
      mimeType: 'image/png',
      buffer: photo,
    });
    await expect(window.getByRole('button', { name: `Remove the photo of choice ${choice}` })).toBeVisible();
  }
  await window.getByRole('button', { name: 'Closes after 1 day' }).click();
  await devin.getByRole('menuitemradio', { name: '3 days' }).click();
  await send.click();
  await devin.locator('[data-sonner-toast]').getByRole('button').click();
  await devin.waitForURL('**/thread/*');

  await bella.goto(devin.url());
  const post = bella.locator('article', { hasText: question });
  await expect(post.locator('.poll img')).toHaveCount(2);
  await expect(post.getByText('0 votes, 3 days left')).toBeVisible();
  await post.getByRole('button', { name: 'Coffee' }).click();
  await expect(post.getByRole('button', { name: /Coffee.*100%/ })).toBeVisible();
  await expect(post.getByText('1 vote, 3 days left')).toBeVisible();
});
