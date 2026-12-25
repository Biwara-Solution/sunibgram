<script lang="ts">
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import EndlessList from '#lib/ui/list/EndlessList.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useChangeComments, useCommunityEventComments } from './useComments.svelte.ts';
  import { useMyProfile } from '#lib/features/people/my-profile/useMyProfile.svelte.ts';
  import type { CommunityEvent } from '#lib/features/community-events/event.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import Comment from './Comment.svelte';
  import CommentField from './CommentField.svelte';

  let { event }: { event: CommunityEvent } = $props();
  const { id, pinned_comment: pinned, comment_count: count, invitees } = $derived(event);
  const username = $derived(auth.user?.username ?? '');
  const myProfileResult = useMyProfile();
  const me = $derived(myProfileResult.data);
  const query = useCommunityEventComments(() => id);
  const change = useChangeComments(() => id);
  // A new key empties the field after a comment was sent.
  let sent = $state(0);
</script>

<section>
  <header class="search-title">
    <h2>{count === 0 ? 'Comments' : `${count} ${count === 1 ? 'comment' : 'comments'}`}</h2>
  </header>
  <div class="reply-box post-row">
    <Avatar {username} avatarUrl={me?.avatar} size={36} />
    {#key sent}
      <CommentField
        label="Your comment"
        ok={change.isPending ? 'Sending' : 'Send'}
        hint={invitees.length > 1 ? 'Write @all to tell everyone who is invited.' : undefined}
        busy={change.isPending}
        error={change.isError ? `Not sent. ${errorText(change.error)}` : undefined}
        onSend={(add) => change.mutate({ add }, { onSuccess: () => (sent = sent + 1) })}
      />
    {/key}
  </div>
  {#if pinned}
    <Comment {event} comment={pinned} isPinned />
  {/if}
  <EndlessList {query} id={(comment) => comment.id}>
    {#snippet row(comment)}
      {#if comment.id !== pinned?.id}
        <Comment {event} {comment} />
      {/if}
    {/snippet}{#snippet empty()}
      <Empty title="No comments yet" text="Ask or tell something about this event." />
    {/snippet}
  </EndlessList>
</section>
