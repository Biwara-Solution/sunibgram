import { api } from '#lib/platform/api/api.ts';

export interface MentionUser {
  user_id: string;
  username: string;
  name: string;
  user_profile: string;
  is_following: boolean;
}

export async function searchMentions(q: string, token: string): Promise<MentionUser[]> {
  const raw = await api.get<{ data: MentionUser[] | null }>(
    `/api/threads/mention?q=${encodeURIComponent(q)}`,
    token
  );
  return raw.data ?? [];
}
