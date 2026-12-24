export type NewsItem = {
  slug: string;
  title: string;
  lede: string;
  /** ISO date, for sorting and showing. */
  date: string;
};

export const NEWS_ITEMS: NewsItem[] = [
  {
    slug: 'sunibgram-enters-beta',
    title: 'Sunibgram is open to every BINUS student',
    lede:
      'The beta starts today. This is what works, what comes later, and how to join.',
    date: '2026-06-03',
  },
];

export function getNewsBySlug(slug: string): NewsItem | undefined {
  return NEWS_ITEMS.find((item) => item.slug === slug);
}

export function formatNewsDate(iso: string): string {
  const d = new Date(`${iso}T00:00:00Z`);
  return d.toLocaleDateString('en-US', {
    year: 'numeric',
    month: 'long',
    day: 'numeric',
    timeZone: 'UTC',
  });
}
