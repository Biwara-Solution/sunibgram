<script lang="ts">
  import { toast } from 'svelte-sonner';
  import PostText from '#lib/features/posts/view/PostText.svelte';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useChangeComments } from './useComments.svelte.ts';
  import type { CommunityEvent, CommunityEventComment } from '#lib/features/community-events/event.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import { toastError } from '#lib/platform/errors/toastError.ts';
  import { shortTimeAgo, timeAgo } from '#lib/platform/time/time.ts';
  import CommentField from './CommentField.svelte';

  let { event, comment, isPinned }: { event: CommunityEvent; comment: CommunityEventComment; isPinned?: boolean } =
    $props();
  const { author, content, created_at: createdAt } = $derived(comment);
  const isMine = $derived(auth.user?.id === author.user_id);
  const change = useChangeComments(() => event.id);
  let opened = $state<'edit' | 'delete'>();
  const close = () => (opened = undefined);
  const pin = () => {
    const on = !isPinned;
    change.mutate(
      { pin: comment, on },
      {
        onSuccess: () => toast(on ? 'Pinned' : 'Unpinned'),
        onError: (error) => toastError(error, "Couldn't change the pin."),
      },
    );
  };
</script>

<article class="post comment">
  {#if isPinned}
    <p class="post-note">
      <Icon name="Pin" size={15} /> Pinned
    </p>
  {/if}
  <div class="post-row">
    <Avatar username={author.username} avatarUrl={author.avatar_url} size={36} />
    <div>
      <div class="post-head">
        <a href={`/profile/${author.user_id}`} class="post-name link">
          {author.username}
        </a>
        <time class="post-time" title={createdAt}>{shortTimeAgo(timeAgo(createdAt))}</time>
        {#if isMine || event.is_admin}
          <Menu label="Comment" class="post-menu">
            {#snippet trigger(props)}
              <button {...props} class="icon-button" aria-label="More options for this comment">
                <Icon name="MoreHorizontal" size={20} />
              </button>
            {/snippet}
            {#if event.is_admin}
              <MenuItem icon={isPinned ? 'PinOff' : 'Pin'} onSelect={pin}>
                {isPinned ? 'Unpin' : 'Pin'}
              </MenuItem>
            {/if}
            {#if isMine}
              <MenuItem icon="Pencil" onSelect={() => (opened = 'edit')}>Edit</MenuItem>
            {/if}
            <MenuItem danger icon="Trash2" onSelect={() => (opened = 'delete')}>Delete</MenuItem>
          </Menu>
        {/if}
      </div>
      {#if opened === 'edit'}
        <CommentField
          label="Edit your comment"
          start={content}
          ok={change.isPending ? 'Saving' : 'Save'}
          busy={change.isPending}
          error={change.isError ? `Not saved. ${errorText(change.error)}` : undefined}
          onCancel={close}
          onSend={(text) => change.mutate({ edit: comment.id, content: text }, { onSuccess: close })}
        />
      {:else}
        <PostText text={content} />
      {/if}
    </div>
  </div>
  {#if opened === 'delete'}
    <Ask
      danger
      title="Delete this comment?"
      text="You cannot undo this."
      ok="Delete comment"
      busy={change.isPending}
      error={change.isError ? errorText(change.error, "Couldn't delete it. Try again.") : undefined}
      onOk={() => change.mutate({ remove: comment.id }, { onSuccess: () => toast('Comment deleted') })}
      onClose={close}
    />
  {/if}
</article>
