import { sitemap } from '#lib/features/about/site/sitemap.ts';

export const prerender = true;
export const GET = () => new Response(sitemap(), { headers: { 'content-type': 'application/xml' } });
