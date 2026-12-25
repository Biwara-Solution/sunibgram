import { mapPerson, type ExplorePerson, type RawExplorePerson } from '#lib/features/explore/found.ts';
import { api } from '#lib/platform/api/api.ts';

// Onboarding follow gate. Empty q → ranked suggestions; q → people search.
// Either way ≤10, self- and admin-excluded (server-enforced).
export async function getOnboardingPeople(token: string, q = '', limit = 10): Promise<ExplorePerson[]> {
  const raw = await api.get<{ data: RawExplorePerson[] }>(
    `/api/users/onboarding/suggestions?q=${encodeURIComponent(q)}&limit=${limit}`,
    token
  );
  return (raw.data ?? []).map(mapPerson);
}
