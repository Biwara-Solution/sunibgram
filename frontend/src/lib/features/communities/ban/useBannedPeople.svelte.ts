import { usePages } from '#lib/platform/lists/usePages.svelte.ts';
import { getBannedPeople } from './api.ts';

export function useBannedPeople(id: () => number, enabled: () => boolean) {
  return usePages(
    () => ['community', id(), 'banned'],
    (params, token) => getBannedPeople(id(), params, token),
    () => ({ enabled: enabled() }),
  );
}
