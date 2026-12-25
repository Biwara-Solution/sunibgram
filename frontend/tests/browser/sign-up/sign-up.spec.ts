import { expect, test } from '@playwright/test';
import { codeFor } from '../people.ts';

test('a new student signs up with the code from the email, sees a feed, and later sets a new password', async ({ page }) => {
  const name = `new${Date.now().toString(36)}`;
  const email = `${name}@binus.ac.id`;
  const go = page.locator('main button[type=submit]');

  const now = page.locator('[aria-current=step]');
  await page.goto('/signup');
  await expect(now).toHaveText('Account');
  await expect(page.getByRole('radio', { name: 'BINUS University' })).toBeChecked();
  await go.click();
  await expect(page.locator('[name=name]')).toBeFocused();
  await page.locator('[name=name]').fill('New Student');
  await page.locator('[name=username]').fill(name);
  await page.getByLabel('BINUS email').fill('new@gmail.com');
  await page.locator('[name=password]').fill('Browser-test-1234');
  await expect(page.getByText('Use an email that ends in @binus.ac.id.')).toBeVisible();
  await page.locator('[name=email]').fill(email);
  await page.getByRole('checkbox').check();
  await expect(page.getByText('Free to use')).toBeVisible();
  await go.click();

  await expect(now).toHaveText('About you');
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

  await page.context().clearCookies();
  await page.goto('/forgot-password');
  await page.locator('[name=email]').fill(email);
  await go.click();
  await expect(page.locator('[name=code]')).toBeFocused();
  // The email of the sign up is there already, so wait for the one that this step sends.
  await expect(async () => expect(await codeFor(email)).not.toBe(code)).toPass();
  await page.locator('[name=code]').fill(await codeFor(email));
  const password = page.locator('[name=password]');
  await password.fill('Browser-test-5678');
  await page.getByRole('button', { name: 'Show password' }).click();
  await expect(password).toHaveAttribute('type', 'text');
  await go.click();

  await page.waitForURL('/login');
  await page.locator('[name=email]').fill(email);
  await password.fill('Browser-test-5678');
  await go.click();
  await expect(page.locator('article').first()).toBeVisible();
});
