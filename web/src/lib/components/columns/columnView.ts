import type { Column } from '#lib/stores/columns.svelte.ts';

export const PAGES = {
  'for-you': ['For you', '/'],
  following: ['Following', '/following'],
  activity: ['Activity', '/notifications'],
  faculty: ['My faculty', '/faculty'],
  saved: ['Saved', '/bookmarks'],
  liked: ['Liked', '/liked'],
  insights: ['Insights', '/insights'],
} as const;

/** What a column is called, and the page with the same posts. */
export function pageOf({ kind, value = '', name = '' }: Column): readonly [title: string, href: string] {
  if (kind === 'feed') return [name, `/feeds/${value}`];
  if (kind === 'profile') return [name, `/profile/${value}`];
  if (kind === 'search') return [`"${value}"`, `/explore?q=${encodeURIComponent(value)}&tab=newest`];
  return PAGES[kind];
}
