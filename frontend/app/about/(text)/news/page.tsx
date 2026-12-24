import type { Metadata } from 'next';
import Link from 'next/link';
import { formatNewsDate, NEWS_ITEMS } from '@/lib/news';

export const metadata: Metadata = {
  title: 'News',
  description: 'What changed in Sunibgram.',
};

export default function NewsPage() {
  return (
    <>
      <h1>News</h1>
      {[...NEWS_ITEMS]
        .sort((a, b) => b.date.localeCompare(a.date))
        .map((item) => (
          <article key={item.slug}>
            <h2>
              <Link href={`/about/news/${item.slug}`}>{item.title}</Link>
            </h2>
            <p>{item.lede}</p>
            <time dateTime={item.date}>{formatNewsDate(item.date)}</time>
          </article>
        ))}
    </>
  );
}
