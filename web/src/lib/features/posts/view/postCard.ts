import type { CommunityVisibility } from '#lib/features/communities/community.ts';
import type { ThreadItem } from '#lib/features/posts/post.ts';

export interface PostCardProps {
  post: ThreadItem;
  /** The post that its own page is about: all of the text, and it does not open on click. */
  main?: boolean;
  /** A line to the next post in the same conversation. */
  line?: boolean;
  hideParent?: boolean;
  /** The list belongs to this post's community, so its name is not repeated. */
  inCommunity?: boolean;
  /** Set when the reader is an admin of the post's community. Says what kind it is. */
  communityAdmin?: CommunityVisibility;
  /** The list is on a profile, where one post can be pinned. */
  onProfile?: boolean;
  /** The list belongs to this post's event, so its name is not repeated. */
  inEvent?: boolean;
  /** The reader organises that event. */
  eventOrganiser?: boolean;
  /** Why the post is in the list. */
  note?: string;
  /** On the first screen: its photo loads at once. */
  first?: boolean;
  onReply?: () => void;
  onDeleted?: () => void;
}
