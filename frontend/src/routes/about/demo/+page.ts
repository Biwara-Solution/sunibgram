import { contain } from '#lib/features/about/demo/sampleServer.ts';

export const prerender = true;
export const ssr = false;

/** Before anything of the app asks the server. */
export const load = contain;
