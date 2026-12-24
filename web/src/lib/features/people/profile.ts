export interface ProfileMessageResponse {
  message: string;
}

// Exact shape the backend returns for profile endpoints
export interface BackendProfileResponse {
  user_id: number;
  name?: string;
  username: string;
  email?: string;
  bio?: string;
  avatar_url?: string | null;
  follower_count?: number;
  following_count?: number;
  faculty?: { faculty_id: number; faculty_name: string } | null;
  faculty_location?: { id: number; name: string; region: string } | null;
  birthday_date?: string;
  created_at?: string;
  is_following?: boolean;
  is_blocked?: boolean;
  follows_you?: boolean;
  followed_by?: string[] | null;
  is_private?: boolean;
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
  bio?: string | null;
  faculty_id?: number | null;
  faculty?: { faculty_id: number; faculty_name: string } | null;
  faculty_location?: { id: number; name: string; region: string } | null;
  birthday_date?: string | null;
  followers_count?: number;
  following_count?: number;
  is_following?: boolean;
  is_blocked?: boolean;
  follows_you?: boolean;
  /** Up to two people the reader follows who follow this account. */
  followed_by: string[];
  is_private?: boolean;
  is_muted?: boolean;
  onboarding_completed?: boolean;
  created_at?: string;
  name_change_available_at?: string | null;
  username_change_available_at?: string | null;
  faculty_location_change_available_at?: string | null;
}

export function mapProfile(raw: BackendProfileResponse): UserProfile {
  return {
    id: raw.user_id,
    name: raw.name,
    username: raw.username,
    email: raw.email,
    avatar: raw.avatar_url ?? null,
    bio: raw.bio ?? null,
    faculty_id: raw.faculty?.faculty_id ?? null,
    faculty: raw.faculty ?? null,
    faculty_location: raw.faculty_location ?? null,
    birthday_date: raw.birthday_date ?? null,
    followers_count: raw.follower_count ?? 0,
    following_count: raw.following_count ?? 0,
    is_following: raw.is_following,
    is_blocked: raw.is_blocked,
    follows_you: raw.follows_you,
    followed_by: raw.followed_by ?? [],
    is_private: raw.is_private,
    is_muted: raw.is_muted,
    onboarding_completed: raw.onboarding_completed ?? false,
    created_at: raw.created_at,
    name_change_available_at: raw.name_change_available_at ?? null,
    username_change_available_at: raw.username_change_available_at ?? null,
    faculty_location_change_available_at: raw.faculty_location_change_available_at ?? null,
  };
}
