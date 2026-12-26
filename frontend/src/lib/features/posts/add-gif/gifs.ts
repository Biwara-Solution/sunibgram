import { api } from '#lib/platform/api/api.ts';

const MEDIA_URL = /^https?:\/\/[^\s"']+\.(gif|webp|mp4)(\?[^\s"']*)?(#[^\s"']*)?$/i;

export interface Gif {
  slug?: string;
  title?: string;
  [key: string]: unknown;
}

interface GifPage {
  data: Gif[];
  has_next: boolean;
}

/** Klipy puts the picture under a different name per size, so this takes the first address that is one. */
export function mediaUrl(node: unknown, depth = 0): string | undefined {
  if (typeof node === 'string') return MEDIA_URL.test(node) ? node : undefined;
  if (depth > 6 || typeof node !== 'object' || node === null) return undefined;
  for (const value of Object.values(node)) {
    const found = mediaUrl(value, depth + 1);
    if (found) return found;
  }
}

export const isGif = (url: string) => /^https:\/\/([\w-]+\.)*klipy\.com\//i.test(url);

export function loadGifs(token: string, query: string, page: number): Promise<GifPage> {
  return api.get(`/api/gifs?${new URLSearchParams({ q: query, page: String(page) })}`, token);
}
