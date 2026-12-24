import { PUBLIC_KLIPY_API_KEY as API_KEY } from '$app/env/public';

const BASE = 'https://api.klipy.com/api/v1';
const MEDIA_URL = /^https?:\/\/[^\s"']+\.(gif|webp|mp4)(\?[^\s"']*)?(#[^\s"']*)?$/i;

export const hasGifs = API_KEY.length > 0;

export interface Gif {
  slug?: string;
  title?: string;
  [key: string]: unknown;
}

interface GifPage {
  result: boolean;
  data?: { data?: Gif[]; current_page?: number; has_next?: boolean };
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

export async function loadGifs(query: string, page: number): Promise<GifPage> {
  const params = new URLSearchParams({ per_page: '24', page: String(page) });
  if (query) params.set('q', query);
  const res = await fetch(`${BASE}/${API_KEY}/gifs/${query ? 'search' : 'trending'}?${params}`);
  const body = (await res.json().catch(() => null)) as GifPage | null;
  // Klipy answers 200 with result false when the key is wrong or used too often.
  if (!res.ok || !body?.result) throw new Error('GIFs did not load');
  return body;
}
