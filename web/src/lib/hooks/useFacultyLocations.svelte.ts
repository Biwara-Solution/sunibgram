import { createQuery } from '@tanstack/svelte-query';
import { getFacultyLocations, type FacultyLocation } from '#lib/services/facultyLocations.ts';
import { auth } from '#lib/stores/auth.svelte.ts';

// Faculty locations are near-static reference data — cache aggressively.
const FACULTY_LOCATION_STALE = 24 * 60 * 60 * 1000;

const FACULTY_LOCATION_GC = 7 * 24 * 60 * 60 * 1000;

// useFacultyLocations fetches the campus list. includeAll=true (event audience)
// adds the "All Regions" option; the default (register/profile) omits it.
export function useFacultyLocations(includeAll: () => boolean = () => false) {
  return createQuery<FacultyLocation[]>(() => ({
    queryKey: ['faculty-locations', includeAll()],
    queryFn: () => getFacultyLocations(includeAll(), auth.token ?? undefined),
    staleTime: FACULTY_LOCATION_STALE,
    gcTime: FACULTY_LOCATION_GC,
  }));
}
