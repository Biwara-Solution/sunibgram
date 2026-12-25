import { error } from '@sveltejs/kit';
import { news } from '#lib/features/about/texts/en/news.ts';

export const load = ({ params }: { params: { slug: string } }) => {
  if (!news.articles.some(({ slug }) => slug === params.slug)) error(404, { message: '' });
};
