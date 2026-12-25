import { expect, type Browser, type Page } from '@playwright/test';

/** The settings of the server under test: SEED_DEV_PASSWORD, and the address of its mailbox (Mailpit). */
const password = process.env.SEED_DEV_PASSWORD ?? '';
const mailbox = process.env.MAIL_URL ?? 'http://127.0.0.1:8025';

/** A window of its own for one demo student, signed in through the login page. */
export async function signIn(browser: Browser, name: 'devin' | 'bella' | 'octa'): Promise<Page> {
  const page = await (await browser.newContext()).newPage();
  await page.goto('/login');
  await page.locator('input[type=email], input[name=email]').first().fill(`${name}@binus.ac.id`);
  await page.locator('input[type=password]').fill(password);
  await page.keyboard.press('Enter');
  await expect(page.getByRole('button', { name: 'New post', exact: true }).first()).toBeVisible();
  return page;
}

/** The code in the newest email to this address. */
export async function codeFor(email: string): Promise<string> {
  let code: string | undefined;
  await expect(async () => {
    const found = await fetch(`${mailbox}/api/v1/search?query=${encodeURIComponent(`to:"${email}"`)}`);
    const [newest] = (await found.json()).messages;
    const message = await (await fetch(`${mailbox}/api/v1/message/${newest.ID}`)).json();
    code = message.Text.match(/\b\d{6}\b/)?.[0];
    expect(code).toBeTruthy();
  }).toPass();
  return code!;
}

/** A word that no other run has used. */
export const unique = (word: string) => `${word} ${Date.now().toString(36)}`;
