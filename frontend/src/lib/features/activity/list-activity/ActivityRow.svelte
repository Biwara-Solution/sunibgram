<script lang="ts" module>
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import FollowButton from '#lib/features/people/follow/FollowButton.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import type { IconName } from '#lib/ui/icon/icons.ts';
  import { clock, dayMonth } from '#lib/features/events/eventTime.ts';
  import { useAccountAction } from '#lib/features/people/block-and-mute/useAccountAction.svelte.ts';
  import { useActivityActions, useLikeNotices } from './useActivity.svelte.ts';
  import { decodeMentionsForEditing } from '#lib/features/people/mention/mentions.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import type { ActivityItem, ActivityType } from './notifications.ts';
  import { shortTimeAgo, timeAgo } from '#lib/platform/time/time.ts';

  const KINDS: Record<ActivityType, [IconName, (item: ActivityItem) => string]> = {
    like: ['Heart', (n) => `${andOthers(n.others)}liked your post`],
    repost: ['Repeat2', (n) => `${andOthers(n.others)}reposted your post`],
    comment: ['MessageCircle', () => 'replied'],
    mention: ['AtSign', () => 'mentioned you'],
    quote: ['Quote', () => 'quoted your post'],
    follow: ['User', () => 'started following you'],
    follow_request: ['User', () => 'asked to follow you'],
    follow_accepted: ['User', () => 'accepted your follow request'],
    community_request: ['Users', (n) => `asked to join ${n.title}`],
    community_accepted: ['Users', (n) => `accepted you into ${n.title}`],
    community_event_invite: ['CalendarDays', (n) => `invited you to ${n.title}`],
    community_event_mention: ['CalendarDays', (n) => `mentioned you in ${n.title}`],
    // These start with the name of the event.
    event_reminder: [
      'CalendarDays',
      (n) => (n.event_start ? `starts ${dayMonth(n.event_start)} at ${clock(n.event_start)}` : 'starts soon'),
    ],
    event_cancelled: ['CalendarDays', () => 'was cancelled by the organiser'],
    event_approved: ['CalendarDays', () => 'was approved. People can join it'],
    event_revision: ['CalendarDays', () => 'needs changes before people can see it'],
    event_declined: ['CalendarDays', () => 'was declined'],
    post_removed: ['Flag', (n) => `Your post was removed: ${n.title}`],
  };

  function andOthers(n: number): string {
    return n > 0 ? `and ${n} ${n === 1 ? 'other' : 'others'} ` : '';
  }
</script>

<script lang="ts">
  let { item }: { item: ActivityItem } = $props();
  const { type, actor, reference_id: id } = $derived(item);
  const [icon, what] = $derived(KINDS[type]);
  const activityActionsResult = useActivityActions(() => item);
  const { remove, answer, isAnswering, forgetActor } = $derived(activityActionsResult);
  const accountActionResult = useAccountAction(
    () => actor.user_id,
    () => actor.username,
  );
  const { act } = $derived(accountActionResult);
  const setLikes = useLikeNotices();
  const isRequest = $derived(type === 'follow_request' || type === 'community_request');
  const isPost = $derived(['like', 'repost', 'comment', 'mention', 'quote'].includes(type));
  const event = $derived(
    item.event_id
      ? `/events/${item.event_id}`
      : type.startsWith('community_event')
        ? `/community-events/${id}`
        : undefined,
  );
  const isOnCampus = $derived(!!item.event_id);
  const isRemoved = $derived(type === 'post_removed');
  const text = $derived(decodeMentionsForEditing(item.text ?? '').text);
  // Nobody did these: the row starts with an icon instead of a photo and a name.
  const isFromApp = $derived(isOnCampus || isRemoved);
</script>

<li class={`activity-row${item.is_new ? ' is-new' : ''}`}>
  <span class={`activity-photo${isFromApp ? ' is-event' : ''}`}>
    {#if isFromApp}
      <Icon name={icon} size={22} />
    {:else}
      <Avatar username={actor.username} avatarUrl={actor.avatar_url} size={40} />
      <span>
        <Icon name={icon} size={13} fill={type === 'like' ? 'currentColor' : 'none'} />
      </span>
    {/if}
  </span>
  <div class="activity-text">
    <p>
      {#if isOnCampus}
        <a href={event!}>{item.title}</a>
      {/if}
      {#if !isFromApp}
        <a href={`/profile/${actor.user_id}`}>{actor.username}</a>
      {/if}
      {what(item)}
      <time>{shortTimeAgo(timeAgo(item.created_at))}</time>
      {#if item.is_new}
        <b> New</b>
      {/if}
    </p>
    {#if isRemoved}
      <span class="truncate">{text || 'Photo or video'}</span>
    {/if}
    {#if isPost}
      <a href={`/thread/${id}`} class="activity-open truncate">
        {text || (item.has_media ? 'Photo or video' : 'See post')}
      </a>
    {/if}
  </div>
  <div class="activity-buttons">
    {#if isRequest}
      <button type="button" class="button is-solid is-small" {...offWhile(isAnswering)} onclick={() => answer(true)}>
        Accept
      </button>
      <button type="button" class="button is-small" {...offWhile(isAnswering)} onclick={() => answer(false)}>
        Decline
      </button>
    {/if}
    {#if type === 'follow'}
      <FollowButton
        userId={actor.user_id}
        username={actor.username}
        initialFollowing={actor.is_following}
        isPrivate={actor.is_private}
        followsYou
        class="button is-solid is-small"
      />
    {/if}
    {#if type === 'community_accepted'}
      <a href={`/communities/${id}`} class="button is-small activity-open">Open</a>
    {/if}
    {#if event}
      <a href={event} class="button is-small activity-open">See event</a>
    {/if}
  </div>
  <Menu label="More" width={230} class="activity-more">
    {#snippet trigger(props)}
      <button
        {...props}
        class="icon-button"
        aria-label={isRemoved
          ? 'More about your removed post'
          : `More about ${isOnCampus ? item.title : actor.username}`}
      >
        <Icon name="MoreHorizontal" size={20} />
      </button>
    {/snippet}
    {#if !isRequest}
      <MenuItem icon="X" iconSize={18} onSelect={remove}>Remove from list</MenuItem>
    {/if}
    {#if !isFromApp}
      <MenuItem
        icon="VolumeX"
        iconSize={18}
        onSelect={() => act({ kind: 'mute', on: true }, { onSuccess: forgetActor })}
      >
        Mute {actor.username}
      </MenuItem>
    {/if}
    {#if type === 'like'}
      <MenuItem icon="BellOff" iconSize={18} onSelect={() => setLikes(false)}>Turn off likes</MenuItem>
    {/if}
  </Menu>
</li>
