import { getFacultyThreads } from './api.ts';
import { usePages } from '#lib/platform/lists/usePages.svelte.ts';

export function useFacultyThreads(facultyId: () => number | null | undefined, enabled: () => boolean = () => true) {
  return usePages(
    () => ['threads', 'faculty', facultyId()],
    (params, token) => getFacultyThreads(facultyId()!, params, token),
    () => ({ enabled: !!facultyId() && enabled() }),
  );
}
