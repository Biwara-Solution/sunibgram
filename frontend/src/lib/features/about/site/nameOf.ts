import type { Language } from '#lib/features/about/language/language.ts';
import { site as en } from '#lib/features/about/texts/en/site.ts';
import { site as id } from '#lib/features/about/texts/id/site.ts';

/** What the menu calls a page. */
export function nameOf(path: string, language: Language) {
  const t = { en, id }[language];
  const pages = [...t.features.pages, ...t.groups.flatMap((group) => group.links), { to: '/about/news', name: t.news }];
  return pages.find((page) => page.to === path)!.name;
}
