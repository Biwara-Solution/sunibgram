import { api } from '../api';

export interface ProfileMessageResponse {
  message: string;
}

// Exact shape the backend returns for profile endpoints
interface BackendProfileResponse {
  user_id: number;
  name?: string;
  username: string;
  email?: string;
  bio?: string;
  avatar_url?: string | null;
  banner_url?: string | null;
  follower_count?: number;
  following_count?: number;
  faculty?: { faculty_id: number; faculty_name: string } | null;
  faculty_location?: { id: number; name: string; region: string } | null;
  birthday_date?: string;
  created_at?: string;
  is_following?: boolean;
  is_blocked?: boolean;
  is_blocked_by?: boolean;
  is_muted?: boolean;
  onboarding_completed?: boolean;
  name_change_available_at?: string | null;
  username_change_available_at?: string | null;
  faculty_location_change_available_at?: string | null;
}

// Frontend model — used throughout components
export interface UserProfile {
  id: number;
  name?: string;
  username: string;
  email?: string;
  avatar?: string | null;
  banner?: string | null;
  bio?: string | null;
  faculty_id?: number | null;
  faculty?: { faculty_id: number; faculty_name: string } | null;
  faculty_location?: { id: number; name: string; region: string } | null;
  birthday_date?: string | null;
  followers_count?: number;
  following_count?: number;
  is_following?: boolean;
  is_blocked?: boolean;
  is_blocked_by?: boolean;
  is_muted?: boolean;
  onboarding_completed?: boolean;
  created_at?: string;
  name_change_available_at?: string | null;
  username_change_available_at?: string | null;
  faculty_location_change_available_at?: string | null;
}

function mapProfile(raw: BackendProfileResponse): UserProfile {
  return {
    id: raw.user_id,
    name: raw.name,
    username: raw.username,
    email: raw.email,
    avatar: raw.avatar_url ?? null,
    banner: raw.banner_url ?? null,
    bio: raw.bio ?? null,
    faculty_id: raw.faculty?.faculty_id ?? null,
    faculty: raw.faculty ?? null,
    faculty_location: raw.faculty_location ?? null,
    birthday_date: raw.birthday_date ?? null,
    followers_count: raw.follower_count ?? 0,
    following_count: raw.following_count ?? 0,
    is_following: raw.is_following,
    is_blocked: raw.is_blocked,
    is_blocked_by: raw.is_blocked_by,
    is_muted: raw.is_muted,
    onboarding_completed: raw.onboarding_completed ?? false,
    created_at: raw.created_at,
    name_change_available_at: raw.name_change_available_at ?? null,
    username_change_available_at: raw.username_change_available_at ?? null,
    faculty_location_change_available_at: raw.faculty_location_change_available_at ?? null,
  };
}

export interface UpdateProfileParams {
  name?: string;
  username?: string;
  avatar?: File | null;
  banner?: File | null;
  bio?: string;
  facultyId?: number | string;
  facultyLocationId?: number | string;
  clearAvatar?: boolean;
  clearBanner?: boolean;
  birthdayDate?: string;
}

function appendOptionalString(formData: FormData, key: string, value?: string | number | boolean): void {
  if (value !== undefined) {
    formData.append(key, String(value));
  }
}

async function putFormData<T>(path: string, formData: FormData, token: string): Promise<T> {
  const baseUrl = (process.env.NEXT_PUBLIC_API_URL ?? '').replace(/\/+$/, '');
  const normalizedPath = path.startsWith('/') ? path : `/${path}`;
  const res = await fetch(`${baseUrl}${normalizedPath}`, {
    method: 'PUT',
    headers: { Authorization: `Bearer ${token}` },
    body: formData,
  });

  if (!res.ok) {
    const error: unknown = await res.json().catch(() => ({ message: 'Request failed' }));
    const message =
      typeof error === 'object' &&
      error !== null &&
      'message' in error &&
      typeof error.message === 'string'
        ? error.message
        : 'Request failed';
    throw new Error(message);
  }

  return res.json() as Promise<T>;
}

export async function getMyProfile(token: string): Promise<UserProfile> {
  const raw = await api.get<BackendProfileResponse>('/api/profile/me', token);
  return mapProfile(raw);
}

// Clears the first-time onboarding gate. Server rejects unless the caller
// already follows the required number of people, so this cannot be bypassed.
export async function completeOnboarding(token: string): Promise<ProfileMessageResponse> {
  return api.post<ProfileMessageResponse>('/api/profile/me/onboarding/complete', undefined, token);
}

export interface OnboardingStatus {
  requiredFollows: number;
  followingCount: number;
}

interface BackendOnboardingStatus {
  required_follows: number;
  following_count: number;
}

// Dynamic onboarding gate sizing. `requiredFollows` is the target (5) capped at
// the number of followable users on the app — 0 when there is no one to follow,
// so the gate can be skipped.
export async function getOnboardingStatus(token: string): Promise<OnboardingStatus> {
  const raw = await api.get<BackendOnboardingStatus>('/api/profile/me/onboarding/status', token);
  return {
    requiredFollows: raw.required_follows ?? 0,
    followingCount: raw.following_count ?? 0,
  };
}

export async function getProfileByUserId(userId: number | string, token: string): Promise<UserProfile> {
  const raw = await api.get<BackendProfileResponse>(`/api/profile/${userId}`, token);
  return mapProfile(raw);
}

export const getProfile = getProfileByUserId;

export interface UsernameChange {
  old_username: string;
  new_username: string;
  changed_at: string;
}

export interface UsernameHistory {
  count: number;
  changes: UsernameChange[];
}

export async function getUsernameHistory(
  userId: number | string,
  token: string
): Promise<UsernameHistory> {
  const raw = await api.get<{ count?: number; changes?: UsernameChange[] }>(
    `/api/profile/${userId}/username-history`,
    token
  );
  return { count: raw.count ?? 0, changes: raw.changes ?? [] };
}

export async function updateMyProfile(
  params: UpdateProfileParams,
  token: string
): Promise<UserProfile> {
  const formData = new FormData();
  appendOptionalString(formData, 'name', params.name);
  appendOptionalString(formData, 'username', params.username);
  appendOptionalString(formData, 'bio', params.bio);
  appendOptionalString(formData, 'faculty_id', params.facultyId);
  appendOptionalString(formData, 'faculty_location_id', params.facultyLocationId);
  appendOptionalString(formData, 'clear_avatar', params.clearAvatar);
  appendOptionalString(formData, 'clear_banner', params.clearBanner);
  appendOptionalString(formData, 'birthday_date', params.birthdayDate);

  if (params.avatar) {
    formData.append('avatar', params.avatar);
  }
  if (params.banner) {
    formData.append('banner', params.banner);
  }

  const raw = await putFormData<BackendProfileResponse>('/api/profile/me', formData, token);
  return mapProfile(raw);
}
