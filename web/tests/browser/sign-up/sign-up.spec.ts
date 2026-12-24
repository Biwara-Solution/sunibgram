import { expect, test } from '@playwright/test';
import { codeFor } from '../people.ts';

test('a new student signs up with the code from the email, follows people and sees a feed', async ({ page }) => {
  const name = `new${Date.now().toString(36)}`;
  const email = `${name}@binus.ac.id`;
  const go = page.locator('main button[type=submit]');

  await page.goto('/signup');
  await go.click();
  await expect(page.locator('[name=name]')).toBeFocused();
  await page.locator('[name=name]').fill('New Student');
  await page.locator('[name=username]').fill(name);
  await page.locator('[name=email]').fill(email);
  for (const field of await page.locator('input[type=password]').all()) await field.fill('Browser-test-1234');
  await page.getByRole('checkbox').check();
  await expect(page.getByText('Free to use.')).toBeVisible();
  await go.click();

  await page.locator('[name=facultyId]').selectOption({ index: 1 });
  await page.locator('[name=facultyLocationId]').selectOption({ index: 1 });
  await go.click();

  const code = await codeFor(email);
  await page.locator('[name=code]').fill(code === '111111' ? '222222' : '111111');
  await go.click();
  await expect(page.getByRole('alert')).toBeVisible();
  await page.locator('[name=code]').fill(code);
  await go.click();

  const open = page.getByRole('button', { name: 'Open my feed' });
  const follow = page.getByRole('button', { name: /^Follow (?!\d)/ });
  await expect(follow.first()).toBeVisible();
  while (!(await open.isVisible())) {
    const left = await follow.count();
    await follow.first().click();
    await expect(follow).toHaveCount(left - 1);
  }
  await open.click();
  await expect(page.locator('article').first()).toBeVisible();
});
