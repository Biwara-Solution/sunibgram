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

export interface Picture {
  url: string;
  width?: number;
  height?: number;
}

/** Called with the GIF that was chosen. */
export type ChooseGif = (gif: Picture) => void;

/** Klipy puts the picture under a different name per size, so this takes the first one with an address. */
export function pictureOf(node: unknown, depth = 0): Picture | undefined {
  if (depth > 6 || typeof node !== 'object' || node === null) return undefined;
  const { width, height } = node as Partial<Picture>;
  for (const value of Object.values(node)) {
    if (typeof value === 'string' && MEDIA_URL.test(value)) return { url: value, width, height };
    const found = pictureOf(value, depth + 1);
    if (found) return found;
  }
}

export const isGif = (url: string) => /^https:\/\/([\w-]+\.)*klipy\.com\//i.test(url);

export function loadGifs(token: string, query: string, page: number): Promise<GifPage> {
  return api.get(`/api/gifs?${new URLSearchParams({ q: query, page: String(page) })}`, token);
}
