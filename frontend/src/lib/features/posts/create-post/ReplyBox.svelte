<script lang="ts">
  import { toast } from 'svelte-sonner';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useCreatePost } from './useCreatePost.svelte.ts';
  import { useMyProfile } from '#lib/features/people/my-profile/useMyProfile.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import type { ThreadItem } from '#lib/features/posts/post.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import PartFields from './PartFields.svelte';
  import { canSend, forgetPreviews, newPart } from './parts.ts';

  /** The reply field on the page of a post. */
  let { post }: { post: ThreadItem } = $props();
  const username = $derived(auth.user?.username ?? '');
  const myProfileResult = useMyProfile();
  const { data: me } = $derived(myProfileResult);
  const create = useCreatePost();
  let box: HTMLDivElement;
  let fields: PartFields;
  let part = $state.raw(newPart());
  const mentions = new Map<string, number>();
  export function insert(text: string) {
    fields.insert(text);
  }
  export function focus() {
    fields.focus();
  }
  const send = () =>
    create.mutate(
      { parts: [part], mentions, replyTo: post },
      {
        onSuccess: () => {
          forgetPreviews(part);
          part = newPart();
          toast('Posted');
          // The empty box turns the button off, which would drop the focus. On a phone the keyboard stays closed.
          if (window.matchMedia('(hover: hover)').matches) box.querySelector('textarea')?.focus();
        },
      },
    );
</script>

<div bind:this={box} class="reply-box post-row">
  <Avatar {username} avatarUrl={me?.avatar} size={36} />
  <div>
    <PartFields
      bind:this={fields}
      {part}
      onChange={(change) => (part = change(part))}
      {mentions}
      label="Your reply"
      placeholder={`Reply to ${post.author.username}`}
    >
      {#snippet end()}
        <button
          type="button"
          class="button is-solid is-small"
          {...offWhile(!canSend(part) || create.isPending)}
          onclick={send}
        >
          {create.isPending ? 'Posting' : 'Post'}
        </button>
      {/snippet}
    </PartFields>
    {#if create.isError}
      <Problem>
        Not sent. {errorText(create.error)}
      </Problem>
    {/if}
  </div>
</div>
