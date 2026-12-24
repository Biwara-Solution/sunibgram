import { getFacultyThreads } from '#lib/services/threads.ts';
import { usePostList } from './usePostList.svelte.ts';

export function useFacultyThreads(facultyId: () => number | null | undefined, enabled: () => boolean = () => true) {
  return usePostList(
    () => ['threads', 'faculty', facultyId()],
    (params, token) => getFacultyThreads(facultyId()!, params, token),
    () => ({ enabled: !!facultyId() && enabled() }),
  );
}
