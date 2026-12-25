import { defineParams } from '@sveltejs/kit/params';

export const params = defineParams({
  /** The public pages are in English, and with this in front in Indonesian. */
  language: (text) => (text === 'id' ? text : undefined),
});
