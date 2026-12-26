export interface RawExplorePerson {
  userId: number;
  user_profile_pic: string;
  username: string;
  name: string;
  bio?: string;
  is_following: boolean;
  follows_you?: boolean;
  faculty?: string;
  mutual_count?: number;
}

export interface ExplorePerson {
  userId: number;
  userProfilePic: string;
  username: string;
  name: string;
  bio?: string;
  isFollowing: boolean;
  followsYou: boolean;
  faculty: string;
  /** How many people the viewer follows who follow this person. */
  mutualCount: number;
}

export interface FoundCommunity {
  community_id: number;
  community_name: string;
  description: string;
  category: string;
  is_private: boolean;
  is_join: boolean;
  is_requested: boolean;
  /** The reader keeps it on top of their own list. */
  is_pinned: boolean;
  banner_url: string;
}

/** One page of a list. It has no next_cursor on the last page. */

export function mapPerson(raw: RawExplorePerson): ExplorePerson {
  return {
    userId: raw.userId,
    userProfilePic: raw.user_profile_pic,
    username: raw.username,
    name: raw.name,
    bio: raw.bio ?? '',
    isFollowing: raw.is_following,
    followsYou: raw.follows_you ?? false,
    faculty: raw.faculty ?? '',
    mutualCount: raw.mutual_count ?? 0,
  };
}
