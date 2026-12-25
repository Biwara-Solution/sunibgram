const AUTH_PAGES = ['/login', '/signup', '/forgot-password'];

/** The page to open after logging in: a path of this site, or Home. */
export function nextPage(next: string | null): string {
  // A backslash or a control character can turn a path into the address of another site.
  // eslint-disable-next-line no-control-regex
  if (!next?.startsWith('/') || /[\\\u0000-\u001f]/.test(next)) return '/';
  const { pathname } = new URL(next, 'http://site.invalid');
  // "//name" is another site too, also when it only appears after ".." is resolved.
  if (next.startsWith('//') || pathname.startsWith('//') || AUTH_PAGES.includes(pathname)) return '/';
  return next;
}
