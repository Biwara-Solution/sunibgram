import type { Handle } from '@sveltejs/kit/hooks';
import { languageOf } from '#lib/features/about/language/language.ts';

/** Runs only at build time. Says in the file that it is a public page, and in which language. */
export const handle: Handle = ({ event, resolve }) =>
  resolve(event, {
    // The letters of both languages. The other font files are for other alphabets.
    preload: ({ type, path }) => type === 'js' || type === 'css' || (type === 'font' && path.includes('dm-sans-latin-wght')),
    transformPageChunk: ({ html }) =>
      /^(\/id)?\/about(\/|$)/.test(event.url.pathname)
        ? html.replace('<html lang="en">', `<html lang="${languageOf(event.url)}" data-public>`)
        : html,
  });
