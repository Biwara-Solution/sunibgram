// Made into HTML at build time, so these pages read without JavaScript and can be found.
export const prerender = true;
export const ssr = true;

/** The address does not say it: the server also shows the front page at / and /id. */
export const load = () => ({ isPublic: true });
