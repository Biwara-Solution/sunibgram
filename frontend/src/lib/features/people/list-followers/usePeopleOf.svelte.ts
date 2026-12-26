import { getPeopleOf, type PeopleKind } from './api.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';

export function usePeopleOf(userId: () => number, kind: () => PeopleKind) {
  return usePages(
    () => [kind(), userId()],
    (params, token) => getPeopleOf(userId(), kind(), params, token),
    () => ({ enabled: userId() > 0 }),
  );
}
