import { expect, test } from '@playwright/test';
import { signIn } from '../people.ts';

test('a visitor sees the front page at /, a student the feed, and Back returns to it', async ({ browser, page }) => {
  await page.goto('/');
  await expect(page.locator('.about h1')).toBeVisible();
  await page.getByRole('contentinfo').getByRole('link', { name: 'Help' }).click();
  await page.waitForURL('**/about/help');
  await page.goBack();
  await expect(page).toHaveURL(/:\d+\/$/);
  await expect(page.locator('.about .demo')).toBeVisible();

  const student = await signIn(browser, 'devin');
  await student.goto('/');
  await expect(student.getByRole('button', { name: 'New post', exact: true }).first()).toBeVisible();
  await expect(student.locator('.about')).toHaveCount(0);
});

test('the demo uses the real app and leaves the page around it alone', async ({ page }) => {
  const asked: string[] = [];
  const errors: string[] = [];
  page.on('request', (request) => {
    if (new URL(request.url()).pathname.startsWith('/api') && request.frame() !== page.mainFrame()) asked.push(request.url());
  });
  page.on('pageerror', (error) => errors.push(error.message));
  await page.goto('/about/posts');
  const demo = page.locator('#polls .demo');
  await demo.scrollIntoViewIfNeeded();
  await page.locator('.about-tabs a').first().focus();
  await demo.scrollIntoViewIfNeeded();
  // The demo opens a window and writes. The keyboard stays where the visitor is.
  await expect(demo.frameLocator('iframe').locator('dialog[open] textarea')).toHaveValue(/\w{3}/, { timeout: 20_000 });
  expect(await page.evaluate(() => document.activeElement?.tagName)).toBe('A');

  const frames = page.frames().slice(1).map((frame) => new URL(frame.url()).pathname);
  expect(new Set(frames)).toEqual(new Set(['/about/demo']));
  expect(await page.evaluate(() => history.length)).toBeLessThanOrEqual(2);
  expect(asked).toEqual([]);
  expect(errors).toEqual([]);
});

test('the footer changes the language and stays on the page', async ({ page }) => {
  await page.goto('/about/help');
  await page.getByRole('contentinfo').getByRole('link', { name: 'ID, Bahasa Indonesia' }).click();
  await page.waitForURL('**/id/about/help');
  await expect(page.locator('html')).toHaveAttribute('lang', 'id');
  await page.goto('/id');
  await expect(page.locator('html')).toHaveAttribute('lang', 'id');
  await expect(page.locator('.about .demo')).toBeVisible();
});

test('the menu of a phone goes back one list, then closes', async ({ browser }) => {
  const phone = { viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true };
  const page = await (await browser.newContext(phone)).newPage();
  await page.goto('/about');
  const button = page.getByRole('banner').getByRole('button', { name: 'Menu' });
  await button.tap();
  const menu = page.getByRole('dialog', { name: 'Menu' });
  await menu.getByRole('button', { name: 'Features' }).tap();
  await expect(menu.getByRole('link', { name: /^Messages/ })).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(menu.getByRole('button', { name: 'Features' })).toBeFocused();
  await page.keyboard.press('Escape');
  await expect(menu).toBeHidden();
  await button.tap();
  await menu.getByRole('button', { name: 'Features' }).tap();
  await menu.getByRole('link', { name: /^Messages/ }).tap();
  await page.waitForURL('**/about/messages');
  await expect(menu).toBeHidden();
});
