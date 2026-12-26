import assert from 'node:assert/strict';
import { readdirSync } from 'node:fs';
import { test } from 'vitest';
import { publicPaths, sitemap } from '#lib/features/about/site/sitemap.ts';
import { news } from '#lib/features/about/texts/en/news.ts';

test('search engines hear of every public page, in both languages', () => {
  const root = 'src/routes/[[lang=language]]/about';
  const pages = readdirSync(root, { recursive: true })
    .map((file) => String(file).replaceAll('\\', '/'))
    .filter((file) => file.endsWith('+page.svelte'))
    .map((file) => `/about/${file}`.replace(/\/\+page\.svelte$/, ''))
    .flatMap((path) => (path.endsWith('[slug]') ? news.articles.map(({ slug }) => path.replace('[slug]', slug)) : path));
  assert.deepEqual(publicPaths().toSorted(), pages.toSorted());

  const addresses = [...sitemap().matchAll(/<loc>([^<]+)<\/loc>/g)].map((found) => found[1]);
  assert.equal(new Set(addresses).size, pages.length * 2);
  for (const address of ['', '/id', '/about/help', '/id/about/help']) {
    assert.ok(addresses.includes(`https://sunibgram.com${address || '/'}`), address);
  }
});
