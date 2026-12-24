export type CommunityVisibility = 'PUBLIC' | 'PRIVATE';

export type CommunityRole = 'MEMBER' | 'ADMIN';

export interface CommunityRule {
  id: number;
  text: string;
}

export interface Community {
  community_id: number;
  name: string;
  description: string;
  rules: CommunityRule[] | null;
  category_id: string;
  category_name: string;
  visibility: CommunityVisibility;
  banner_url: string;
  member_count: number;
  /** What the reader is here. Empty for someone who is not a member. */
  role: CommunityRole | '';
  is_requested: boolean;
  /** An admin banned the reader. */
  is_banned: boolean;
}

export interface CommunityPerson {
  user_id: number;
  username: string;
  name: string;
  avatar_url: string;
  faculty: string;
  role: CommunityRole;
  is_following: boolean;
  /** The reader may remove this person or change their role. */
  can_manage: boolean;
}

export interface BannedPerson {
  user_id: number;
  username: string;
  avatar_url: string;
  faculty: string;
  reason: string;
  created_at: string;
  /** 0 when that admin deleted their account. */
  banned_by: number;
  banned_name: string;
}

export interface JoinRequest {
  user_id: number;
  name: string;
  username: string;
  avatar_url: string;
  faculty: string;
  created_at: string;
}

export interface Category {
  id: string;
  name: string;
}

export interface CommunityFields {
  name: string;
  description: string;
  categoryId: string;
  visibility: CommunityVisibility;
  /** Rules that stay as they are. They come before the new ones. */
  keepRules: number[];
  newRules: string[];
  banner?: File;
  clearBanner?: boolean;
  /** Said yes to showing the old posts of a private community to every student. */
  confirmPublic?: boolean;
}

export const url = (id: number, rest = '') => `/api/communities/${id}${rest}`;

export type CommunitySort = 'latest' | 'top';
