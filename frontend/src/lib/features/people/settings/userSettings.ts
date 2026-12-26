import { api } from '#lib/platform/api/api.ts';

export type UserTheme = 'black' | 'white' | 'system';

export interface UserSettings {
  user_id: number;
  is_private: boolean;
  user_theme: UserTheme;
  /** Likes show in Activity. */
  like_notices: boolean;
  /** The age at which posts go to the archive by themselves. 0 is off. */
  archive_after_days: number;
}

export interface MessageResponse {
  message: string;
}

export function getMyUserSettings(token: string): Promise<UserSettings> {
  return api.get<UserSettings>('/api/user-settings/me', token);
}

export function updateMyUserSettings(
  params: { is_private: boolean },
  token: string
): Promise<MessageResponse> {
  return api.put<MessageResponse>('/api/user-settings/me', params, token);
}

export function updateMyUserTheme(
  params: { user_theme: UserTheme },
  token: string
): Promise<MessageResponse> {
  return api.put<MessageResponse>('/api/user-settings/me/theme', params, token);
}

export function setLikeNotices(on: boolean, token: string): Promise<MessageResponse> {
  return api.put<MessageResponse>('/api/user-settings/me/like-notices', { on }, token);
}
