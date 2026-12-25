import { publicAddress } from '#lib/features/about/language/language.ts';
import { news } from '#lib/features/about/texts/en/news.ts';
import { site } from '#lib/features/about/texts/en/site.ts';

/** Every public page, at its address in English. */
export const publicPaths = () => [
  '/about',
  ...new Set([...site.features.pages, ...site.groups.flatMap((group) => group.links)].map((page) => page.to)),
  '/about/news',
  ...news.articles.map(({ slug }) => `/about/news/${slug}`),
];

/** For search engines: each page in both languages, and that the two belong together. */
export function sitemap() {
  const pages = publicPaths().flatMap((path) => {
    const [en, id] = [publicAddress(path, 'en'), publicAddress(path, 'id')];
    const links = Object.entries({ en, id, 'x-default': en })
      .map(([language, address]) => `<xhtml:link rel="alternate" hreflang="${language}" href="${address}"/>`)
      .join('');
    return [en, id].map((address) => `<url><loc>${address}</loc>${links}</url>`);
  });
  return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${pages.join('\n')}
</urlset>
`;
}
