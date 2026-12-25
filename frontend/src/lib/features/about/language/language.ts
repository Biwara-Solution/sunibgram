/** The languages of the public pages. The app itself is in English. */
export type Language = 'en' | 'id';

/** English pages have the short address, the others start with their language. */
export const languageOf = (url: { pathname: string }): Language => (/^\/id(\/|$)/.test(url.pathname) ? 'id' : 'en');
export const inLanguage = (path: string, language: Language) => (language === 'id' ? `/id${path}` : path);

/** For someone who is not signed in, the server shows /about at / and /id/about at /id. */
export const isFront = (url: { pathname: string }) => url.pathname === '/' || url.pathname === '/id';
/** The address of this page in English. */
export const englishPath = (url: { pathname: string }) => (isFront(url) ? '/about' : url.pathname.replace(/^\/id(?=\/)/, ''));

const HOME = 'https://sunibgram.com';
/** The address that search engines should show. The front page of the site is the one about the app. */
export const publicAddress = (path: string, language: Language) =>
  HOME + (inLanguage(path === '/about' ? '' : path, language) || '/');
