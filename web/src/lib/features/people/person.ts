export interface Person {
  user_id: number;
  name?: string;
  username: string;
  avatar_url?: string | null;
  faculty_name?: string;
}

export interface FollowUser extends Person {
  is_following: boolean;
  follows_you: boolean;
}

export interface FollowListResponse {
  data: FollowUser[];
  meta: { total: number; page: number; limit: number };
}

export interface FollowListParams {
  page?: number;
  limit?: number;
}
