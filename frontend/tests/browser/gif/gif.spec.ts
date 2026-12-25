import { expect, test, type Page } from '@playwright/test';
import { signIn, unique } from '../people.ts';

const picture = Buffer.from('R0lGODlhAQABAIAAAP8AAP///ywAAAAAAQABAAACAkQBADs=', 'base64');

/** Answers in place of KLIPY, so the test needs no key and no internet. */
async function fakeKlipy(page: Page) {
  let broken = true;
  await page.route('https://api.klipy.com/**', (route) => {
    const { pathname, searchParams } = new URL(route.request().url());
    if (broken) {
      broken = false;
      return route.fulfill({ json: { result: false } });
    }
    const name = pathname.endsWith('/search') ? searchParams.get('q')! : 'trending';
    const url = `https://static.klipy.com/${name}.gif`;
    const data = name === 'nothing' ? [] : [{ slug: name, title: name, file: { md: { gif: { url } } } }];
    return route.fulfill({ json: { result: true, data: { data, current_page: 1, has_next: false } } });
  });
  await page.route('https://static.klipy.com/**', (route) =>
    route.fulfill({ contentType: 'image/gif', headers: { 'access-control-allow-origin': '*' }, body: picture }),
  );
}

async function openGifs(page: Page) {
  await page.getByRole('button', { name: 'Add a GIF or emoji' }).last().click();
  await page.getByRole('button', { name: 'GIF', exact: true }).click();
}

test('a GIF is searched, sent in a message and put in a post', async ({ browser }) => {
  test.skip(!process.env.PUBLIC_KLIPY_API_KEY, 'The website was built without a key, so it has no GIFs.');
  const devin = await signIn(browser, 'devin');
  await fakeKlipy(devin);
  await devin.goto('/messages');
  await devin.getByRole('button', { name: 'New message' }).first().click();
  const window = devin.getByRole('dialog');
  await window.getByRole('searchbox').fill('hana');
  await window.getByRole('checkbox', { name: /hana/i }).check();
  await window.getByRole('button', { name: /^Write to hana/i }).click();
  await devin.waitForURL('**/messages?*');

  await openGifs(devin);
  await devin.getByRole('alert').getByRole('button', { name: 'Try again' }).click();
  await expect(devin.getByRole('button', { name: 'Add trending' })).toBeVisible();
  const search = devin.getByRole('textbox', { name: 'Search GIFs' });
  await search.fill('nothing');
  await expect(devin.getByText('No GIFs found')).toBeVisible();
  await search.fill('cat');
  await devin.getByRole('button', { name: 'Add cat' }).click();
  await expect(devin.getByRole('log').locator('img[src="https://static.klipy.com/cat.gif"]').last()).toBeVisible();

  const text = unique('Browser GIF');
  await devin.goto('/');
  await devin.getByRole('button', { name: 'New post', exact: true }).first().click();
  await devin.getByRole('combobox', { name: 'Your post' }).fill(text);
  await openGifs(devin);
  await devin.getByRole('button', { name: 'Add trending' }).click();
  await expect(devin.locator('.attachment-remove')).toHaveCount(1);
  await devin.getByRole('dialog').getByRole('button', { name: 'Post', exact: true }).click();
  await devin.locator('[data-sonner-toast]').getByRole('button').click();
  await devin.waitForURL('**/thread/*');
  await expect(devin.locator('article', { hasText: text }).locator('img[src*="media"]').first()).toBeVisible();
});
