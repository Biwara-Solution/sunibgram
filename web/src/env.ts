import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
  /** Optional. Without it the button for GIFs does not show. */
  PUBLIC_KLIPY_API_KEY: { public: true, static: true, schema: (key) => key ?? '' },
});
