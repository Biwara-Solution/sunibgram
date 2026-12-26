import { api } from '#lib/platform/api/api.ts';

export function hideThread(id: number, token: string): Promise<void> {
  return api.post<void>(`/api/threads/${id}/hide`, undefined, token);
}

export function unhideThread(id: number, token: string): Promise<void> {
  return api.delete<void>(`/api/threads/${id}/hide`, token);
}
