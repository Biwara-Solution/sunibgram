import { mapPerson, type ExplorePerson, type RawExplorePerson } from '#lib/features/explore/found.ts';
import { api } from '#lib/platform/api/api.ts';

export async function getSuggestedPeople(token: string, limit = 10): Promise<ExplorePerson[]> {
  const raw = await api.get<{ data: RawExplorePerson[] }>(
    `/api/users/suggested?limit=${limit}`,
    token
  );
  return raw.data.map(mapPerson);
}

export async function getSuggestedPeoplePreview(token: string): Promise<ExplorePerson[]> {
  const raw = await api.get<{ data: RawExplorePerson[] }>('/api/users/suggested/preview', token);
  return (raw.data ?? []).map(mapPerson);
}

export async function getMutualSuggestions(token: string, page: number, limit = 10): Promise<ExplorePerson[]> {
  const raw = await api.get<{ data: RawExplorePerson[] }>(
    `/api/users/suggestions/mutual?page=${page}&limit=${limit}`,
    token
  );
  return (raw.data ?? []).map(mapPerson);
}
