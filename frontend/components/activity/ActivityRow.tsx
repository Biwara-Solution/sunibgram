'use client';

import Link from 'next/link';
import { Avatar } from '@/components/shared/Avatar';
import { FollowButton } from '@/components/shared/FollowButton';
import {
  AtSign,
  BellOff,
  CalendarDays,
  Heart,
  MessageCircle,
  MoreHorizontal,
  Repeat2,
  User,
  Users,
  VolumeX,
  X,
  type AppIconType,
} from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { useAccountAction } from '@/hooks/useAccountAction';
import { useActivityActions, useLikeNotices } from '@/hooks/useActivity';
import type { ActivityItem, ActivityType } from '@/lib/services/notifications';
import { shortTimeAgo, timeAgo } from '@/lib/utils';

const KINDS: Record<ActivityType, [AppIconType, (item: ActivityItem) => string]> = {
  like: [Heart, (n) => `${andOthers(n.others)}liked your post`],
  repost: [Repeat2, (n) => `${andOthers(n.others)}reposted your post`],
  comment: [MessageCircle, () => 'replied'],
  mention: [AtSign, () => 'mentioned you'],
  follow: [User, () => 'started following you'],
  follow_request: [User, () => 'asked to follow you'],
  follow_accepted: [User, () => 'accepted your follow request'],
  community_request: [Users, (n) => `asked to join ${n.title}`],
  community_accepted: [Users, (n) => `accepted you into ${n.title}`],
  community_event_invite: [CalendarDays, (n) => `invited you to ${n.title}`],
  community_event_mention: [CalendarDays, (n) => `mentioned you in ${n.title}`],
};

function andOthers(n: number): string {
  return n > 0 ? `and ${n} ${n === 1 ? 'other' : 'others'} ` : '';
}

export function ActivityRow({ item }: { item: ActivityItem }) {
  const { type, actor, reference_id: id } = item;
  const [Icon, what] = KINDS[type];
  const { remove, answer, isAnswering, forgetActor } = useActivityActions(item);
  const { act } = useAccountAction(actor.user_id, actor.username);
  const setLikes = useLikeNotices();

  const isRequest = type === 'follow_request' || type === 'community_request';
  const isPost = ['like', 'repost', 'comment', 'mention'].includes(type);
  const isEvent = type.startsWith('community_event');

  return (
    <li className={`activity-row${item.is_new ? ' is-new' : ''}`}>
      <span className="activity-photo">
        <Avatar username={actor.username} avatarUrl={actor.avatar_url} size={40} />
        <span>
          <Icon size={13} fill={type === 'like' ? 'currentColor' : 'none'} />
        </span>
      </span>
      <div className="activity-text">
        <p>
          <Link href={`/profile/${actor.user_id}`}>{actor.username}</Link> {what(item)}{' '}
          <time>{shortTimeAgo(timeAgo(item.created_at))}</time>
          {item.is_new && <b> New</b>}
        </p>
        {isPost && (
          <Link href={`/thread/${id}`} className="activity-open truncate">
            {item.text || (item.has_media ? 'Photo or video' : 'See post')}
          </Link>
        )}
      </div>
      <div className="activity-buttons">
        {isRequest && (
          <>
            <button type="button" className="button is-solid is-small" disabled={isAnswering} onClick={() => answer(true)}>
              Accept
            </button>
            <button type="button" className="button is-small" disabled={isAnswering} onClick={() => answer(false)}>
              Decline
            </button>
          </>
        )}
        {type === 'follow' && (
          <FollowButton
            userId={actor.user_id}
            username={actor.username}
            initialFollowing={actor.is_following}
            isPrivate={actor.is_private}
            followsYou
            className="button is-solid is-small"
          />
        )}
        {type === 'community_accepted' && (
          <Link href={`/communities/${id}`} className="button is-small activity-open">
            Open
          </Link>
        )}
        {isEvent && (
          <Link href={`/community-events/${id}`} className="button is-small activity-open">
            See event
          </Link>
        )}
      </div>
      <Menu
        label="More"
        width={230}
        className="activity-more"
        trigger={(props) => (
          <button {...props} className="icon-button" aria-label={`More about ${actor.username}`}>
            <MoreHorizontal size={20} />
          </button>
        )}
      >
        {!isRequest && (
          <MenuItem icon={<X size={18} />} onSelect={remove}>
            Remove from list
          </MenuItem>
        )}
        <MenuItem icon={<VolumeX size={18} />} onSelect={() => act({ kind: 'mute', on: true }, { onSuccess: forgetActor })}>
          Mute {actor.username}
        </MenuItem>
        {type === 'like' && (
          <MenuItem icon={<BellOff size={18} />} onSelect={() => setLikes(false)}>
            Turn off likes
          </MenuItem>
        )}
      </Menu>
    </li>
  );
}
