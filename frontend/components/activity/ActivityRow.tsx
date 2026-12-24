'use client';

import Link from 'next/link';
import { Avatar } from '@/components/shared/Avatar';
import { FollowButton } from '@/components/shared/FollowButton';
import {
  AtSign,
  BellOff,
  CalendarDays,
  Flag,
  Heart,
  MessageCircle,
  MoreHorizontal,
  Quote,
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
import { clock, dayMonth } from '@/lib/eventTime';
import { decodeMentionsForEditing } from '@/lib/mentions';
import type { ActivityItem, ActivityType } from '@/lib/services/notifications';
import { shortTimeAgo, timeAgo } from '@/lib/utils';
import { offWhile } from '@/lib/offWhile';

const KINDS: Record<ActivityType, [AppIconType, (item: ActivityItem) => string]> = {
  like: [Heart, (n) => `${andOthers(n.others)}liked your post`],
  repost: [Repeat2, (n) => `${andOthers(n.others)}reposted your post`],
  comment: [MessageCircle, () => 'replied'],
  mention: [AtSign, () => 'mentioned you'],
  quote: [Quote, () => 'quoted your post'],
  follow: [User, () => 'started following you'],
  follow_request: [User, () => 'asked to follow you'],
  follow_accepted: [User, () => 'accepted your follow request'],
  community_request: [Users, (n) => `asked to join ${n.title}`],
  community_accepted: [Users, (n) => `accepted you into ${n.title}`],
  community_event_invite: [CalendarDays, (n) => `invited you to ${n.title}`],
  community_event_mention: [CalendarDays, (n) => `mentioned you in ${n.title}`],
  // These start with the name of the event.
  event_reminder: [CalendarDays, (n) => (n.event_start ? `starts ${dayMonth(n.event_start)} at ${clock(n.event_start)}` : 'starts soon')],
  event_cancelled: [CalendarDays, () => 'was cancelled by the organiser'],
  event_approved: [CalendarDays, () => 'was approved. People can join it'],
  event_revision: [CalendarDays, () => 'needs changes before people can see it'],
  event_declined: [CalendarDays, () => 'was declined'],
  post_removed: [Flag, (n) => `Your post was removed: ${n.title}`],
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
  const isPost = ['like', 'repost', 'comment', 'mention', 'quote'].includes(type);
  const event = item.event_id ? `/events/${item.event_id}` : type.startsWith('community_event') ? `/community-events/${id}` : undefined;
  const isOnCampus = !!item.event_id;
  const isRemoved = type === 'post_removed';
  const text = decodeMentionsForEditing(item.text ?? '').text;
  // Nobody did these: the row starts with an icon instead of a photo and a name.
  const isFromApp = isOnCampus || isRemoved;

  return (
    <li className={`activity-row${item.is_new ? ' is-new' : ''}`}>
      <span className={`activity-photo${isFromApp ? ' is-event' : ''}`}>
        {isFromApp ? (
          <Icon size={22} />
        ) : (
          <>
            <Avatar username={actor.username} avatarUrl={actor.avatar_url} size={40} />
            <span>
              <Icon size={13} fill={type === 'like' ? 'currentColor' : 'none'} />
            </span>
          </>
        )}
      </span>
      <div className="activity-text">
        <p>
          {isOnCampus && <Link href={event!}>{item.title}</Link>}
          {!isFromApp && <Link href={`/profile/${actor.user_id}`}>{actor.username}</Link>} {what(item)}{' '}
          <time>{shortTimeAgo(timeAgo(item.created_at))}</time>
          {item.is_new && <b> New</b>}
        </p>
        {isRemoved && <span className="truncate">{text || 'Photo or video'}</span>}
        {isPost && (
          <Link href={`/thread/${id}`} className="activity-open truncate">
            {text || (item.has_media ? 'Photo or video' : 'See post')}
          </Link>
        )}
      </div>
      <div className="activity-buttons">
        {isRequest && (
          <>
            <button type="button" className="button is-solid is-small" {...offWhile(isAnswering)} onClick={() => answer(true)}>
              Accept
            </button>
            <button type="button" className="button is-small" {...offWhile(isAnswering)} onClick={() => answer(false)}>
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
        {event && (
          <Link href={event} className="button is-small activity-open">
            See event
          </Link>
        )}
      </div>
      <Menu
        label="More"
        width={230}
        className="activity-more"
        trigger={(props) => (
          <button {...props} className="icon-button" aria-label={isRemoved ? 'More about your removed post' : `More about ${isOnCampus ? item.title : actor.username}`}>
            <MoreHorizontal size={20} />
          </button>
        )}
      >
        {!isRequest && (
          <MenuItem icon={<X size={18} />} onSelect={remove}>
            Remove from list
          </MenuItem>
        )}
        {!isFromApp && (
          <MenuItem icon={<VolumeX size={18} />} onSelect={() => act({ kind: 'mute', on: true }, { onSuccess: forgetActor })}>
            Mute {actor.username}
          </MenuItem>
        )}
        {type === 'like' && (
          <MenuItem icon={<BellOff size={18} />} onSelect={() => setLikes(false)}>
            Turn off likes
          </MenuItem>
        )}
      </Menu>
    </li>
  );
}
