import type { Language } from '#lib/features/about/language/language.ts';

const inWords = (date: string, language: Language, options: Intl.DateTimeFormatOptions) =>
  new Date(`${date}T00:00:00Z`).toLocaleDateString(language === 'id' ? 'id-ID' : 'en-GB', { ...options, timeZone: 'UTC' });

/** 2026-12-25 in words. */
export const newsDate = (date: string, language: Language) => inWords(date, language, { dateStyle: 'long' });
export const newsMonth = (date: string, language: Language) =>
  inWords(date, language, { month: 'long', year: 'numeric' });
