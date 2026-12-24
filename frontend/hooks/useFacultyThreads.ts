'use client';

import { getFacultyThreads } from '@/lib/services/threads';
import { usePostList } from './usePostList';

export function useFacultyThreads(facultyId: number | null | undefined, enabled = true) {
  return usePostList(
    ['threads', 'faculty', facultyId],
    (params, token) => getFacultyThreads(facultyId!, params, token),
    { enabled: !!facultyId && enabled }
  );
}
