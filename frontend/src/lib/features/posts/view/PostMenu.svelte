<script lang="ts" module>
  import { goto } from '$app/navigation';
  import { toast } from 'svelte-sonner';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { isDeletedWithCommunity } from '#lib/features/communities/delete-community/useDeleteCommunity.svelte.ts';
  import {
  usePinCommunityPost,
  useRemoveCommunityPost,
} from '#lib/features/communities/manage-posts/useManagePosts.svelte.ts';
  import { usePinEventPost } from '#lib/features/events/pin-post/usePinEventPost.svelte.ts';
  import type { FoldKind } from '#lib/features/posts/hide/usePostModeration.svelte.ts';
  import { useCopyLink } from '#lib/features/posts/share/useShareThread.svelte.ts';
  import { useArchivePost } from '#lib/features/posts/archive/useArchivePost.svelte.ts';
  import { useDeletePost } from '#lib/features/posts/delete-post/useDeletePost.svelte.ts';
  import { usePinPost } from '#lib/features/posts/pin/usePinPost.svelte.ts';
  import type { CommunityVisibility } from '#lib/features/communities/community.ts';
  import type { ThreadItem } from '#lib/features/posts/post.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import { postIdOf } from '#lib/features/posts/threadCache.ts';

  function whyText({ reason, author, community }: ThreadItem): string {
    switch (reason?.kind) {
      case 'replies':
        return `You reply to ${author.username} often.`;
      case 'community':
        return `It is in ${community?.name ?? 'a community'}, your community.`;
      case 'following':
        return `You follow ${author.username}.`;
      case 'friends':
        return reason.count === 1 ? 'Someone you follow liked it.' : `${reason.count} people you follow liked it.`;
      case 'faculty':
        return 'It is new in your faculty.';
      case 'popular':
        return 'It is popular on campus.';
      default:
        return 'It is a new post on campus.';
    }
  }
</script>

<script lang="ts">
  interface PostMenuProps {
    post: ThreadItem;
    /** Set when the reader is an admin of the post's community. Says what kind it is. */
    communityAdmin?: CommunityVisibility;
    /** The reader organises the event that this list of posts is about. */
    eventOrganiser?: boolean;
    onEdit: () => void;
    onFold: (kind: FoldKind) => void;
    onDeleted?: () => void;
  }
  let { post, communityAdmin, eventOrganiser, onEdit, onFold, onDeleted }: PostMenuProps = $props();
  let opened = $state<'why' | 'report' | 'replies' | 'delete' | 'remove'>();
  const id = $derived(postIdOf(post));
  const copyLink = useCopyLink(() => id);
  const remove = useDeletePost(() => post);
  const kind = $derived(communityAdmin ?? 'PUBLIC');
  const isAdmin = $derived(!!communityAdmin && !!post.community);
  const isLost = $derived(isDeletedWithCommunity(post, kind));
  const pin = usePinPost(() => post);
  const archive = useArchivePost(() => post);
  const pinInCommunity = usePinCommunityPost(() => post);
  const pinInEvent = usePinEventPost(() => post);
  const takeOut = useRemoveCommunityPost(
    () => post,
    () => kind,
  );
  const mine = $derived(post.author.id === auth.user?.id);
  const name = $derived(post.author.username);
  const replies = $derived(post.stats.comments);
  const close = () => (opened = undefined);
</script>

<Menu label="Post" class="post-menu">
  {#snippet trigger(props)}
    <button {...props} class="icon-button" aria-label="More options for this post">
      <Icon name="MoreHorizontal" size={20} />
    </button>
  {/snippet}
  {#if isAdmin && !post.parent_id}
    <MenuItem icon={post.pinned_by_admin ? 'PinOff' : 'Pin'} onSelect={() => pinInCommunity.mutate()}>
      {post.pinned_by_admin ? 'Unpin in community' : 'Pin in community'}
    </MenuItem>
  {/if}
  {#if eventOrganiser && !post.parent_id}
    <MenuItem icon={post.pinned_by_event_admin ? 'PinOff' : 'Pin'} onSelect={() => pinInEvent.mutate()}>
      {post.pinned_by_event_admin ? 'Unpin in event' : 'Pin in event'}
    </MenuItem>
  {/if}
  {#if mine}
    <MenuItem icon="Pencil" onSelect={onEdit}>Edit</MenuItem>
  {/if}
  {#if mine && !post.parent_id && !post.ends_at}
    <MenuItem icon={post.is_pin ? 'PinOff' : 'Pin'} onSelect={() => pin.mutate()}>
      {post.is_pin ? 'Unpin from profile' : 'Pin to profile'}
    </MenuItem>
  {/if}
  {#if mine && !post.parent_id}
    <MenuItem icon="Archive" onSelect={() => archive.mutate(undefined, { onSuccess: onDeleted })}>Archive</MenuItem>
  {/if}
  {#if mine && !post.parent_id && !post.community && !post.ends_at}
    <MenuItem icon="MessageCircle" onSelect={() => (opened = 'replies')}>Who can reply</MenuItem>
  {/if}
  {#if mine}
    <MenuItem icon="BarChart3" onSelect={() => goto(`/insights/${id}`)}>Insights</MenuItem>
  {/if}
  <MenuItem icon="Link2" onSelect={() => void copyLink()}>Copy link</MenuItem>
  <hr />
  {#if !mine && post.reason}
    <MenuItem icon="EyeOff" onSelect={() => onFold('hide')}>Not interested</MenuItem>
    <MenuItem icon="Eye" onSelect={() => (opened = 'why')}>Why you see this</MenuItem>
    <hr />
  {/if}
  {#if mine}
    <MenuItem danger icon="Trash2" onSelect={() => (opened = 'delete')}>Delete</MenuItem>
  {:else}
    {#if isAdmin}
      <MenuItem danger icon="X" onSelect={() => (opened = 'remove')}>Remove from community</MenuItem>
    {/if}
    <MenuItem icon="VolumeX" onSelect={() => onFold('mute')}>
      Mute {name}
    </MenuItem>
    <MenuItem danger icon="Ban" onSelect={() => onFold('block')}>
      Block {name}
    </MenuItem>
    <MenuItem danger icon="Flag" onSelect={() => (opened = 'report')}>Report</MenuItem>
  {/if}
</Menu>
{#if opened === 'why'}
  <Modal title="Why you see this" width={420} onClose={close}>
    <div style:padding="20px">
      <p>{whyText(post)}</p>
      <p style:margin-top="12px">
        <a href="/about/algorithm" class="link" style:color="var(--link)">How the feed works</a>
      </p>
    </div>
  </Modal>
{/if}
{#if opened === 'replies'}
  {#await import('#lib/features/posts/reply-permission/ReplyRule.svelte') then { default: ReplyRule }}
    <ReplyRule {post} onClose={close} />
  {/await}
{/if}
{#if opened === 'report'}
  {#await import('#lib/features/reports/send-report/ReportWindow.svelte') then { default: ReportWindow }}
    <ReportWindow target={{ post: id }} onClose={close} />
  {/await}
{/if}
{#if opened === 'remove'}
  <Ask
    danger
    title={post.parent_id ? 'Remove this reply?' : 'Remove this post?'}
    text={isLost
      ? 'It is deleted for everyone. You cannot undo this.'
      : `It stays on the profile of ${name}, without the community.`}
    ok="Remove"
    busy={takeOut.isPending}
    error={takeOut.isError ? errorText(takeOut.error, "Couldn't remove it. Try again.") : undefined}
    onOk={() =>
      takeOut.mutate(undefined, {
        onSuccess: () => {
          close();
          toast('Removed from the community');
          if (isLost) onDeleted?.();
        },
      })}
    onClose={close}
  />
{/if}
{#if opened === 'delete'}
  <Ask
    danger
    title="Delete this post?"
    text={replies > 0
      ? `Its ${replies === 1 ? 'reply stays' : `${replies} replies stay`}, without your post above. You cannot undo this.`
      : 'You cannot undo this.'}
    ok="Delete post"
    busy={remove.isPending}
    error={remove.isError ? errorText(remove.error, "Couldn't delete the post. Try again.") : undefined}
    onOk={() =>
      remove.mutate(undefined, {
        onSuccess: () => {
          toast('Post deleted');
          onDeleted?.();
        },
      })}
    onClose={close}
  />
{/if}
