import { expect, test } from '@playwright/test';
import { signIn, unique } from '../people.ts';

const day = (days: number) => new Date(Date.now() + days * 86_400_000).toISOString().slice(0, 16);

test('an official event waits for an admin, and shows for everyone after the approval', async ({ browser }) => {
  const title = unique('Browser event');
  const [devin, octa, bella] = await Promise.all([
    signIn(browser, 'devin'),
    signIn(browser, 'octa'),
    signIn(browser, 'bella'),
  ]);

  await devin.goto('/events');
  await devin.locator('main').getByRole('button', { name: 'Create' }).first().click();
  const form = devin.getByRole('dialog');
  await form.getByRole('radio', { name: /^Official/ }).check();
  await form.getByLabel('Title').fill(title);
  await form.getByLabel('Starts').fill(day(3));
  await form.getByLabel('Ends').fill(day(4));
  await form.getByLabel('Place').fill('Browser hall');
  await form.getByLabel('Details').fill('Made by the browser test.');
  await form
    .locator('input[type=file][accept*=pdf]')
    .setInputFiles({ name: 'letter.pdf', mimeType: 'application/pdf', buffer: Buffer.from('%PDF-1.4\n%%EOF\n') });
  await form.getByRole('button', { name: 'Send for review' }).click();
  await expect(form).toBeHidden();

  await bella.goto('/events');
  await expect(bella.locator('main').getByRole('link').first()).toBeVisible();
  await expect(bella.getByText(title)).toHaveCount(0);

  await octa.goto('/admin/events');
  await octa.getByText(title).first().click();
  await octa.getByRole('button', { name: /^Approve/ }).last().click();
  await expect(octa.getByText('Approved').first()).toBeVisible();

  await bella.reload();
  await expect(bella.getByText(title).first()).toBeVisible();
});
