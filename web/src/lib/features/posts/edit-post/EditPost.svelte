<script lang="ts">
  import { untrack } from 'svelte';
  import { isVideo } from '#lib/features/posts/media/postMedia.ts';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useEditPost } from './useEditPost.svelte.ts';
  import { decodeMentionsForEditing, encodeMentions } from '#lib/features/people/mention/mentions.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import type { ThreadItem } from '#lib/features/posts/post.ts';
  import AttachmentTile from '#lib/features/posts/create-post/AttachmentTile.svelte';
  import PartFields from '#lib/features/posts/create-post/PartFields.svelte';
  import { charsLeft, forgetPreviews, newPart } from '#lib/features/posts/create-post/parts.ts';

  /** Changes a post in the place where it is read. A poll stays as it is, because people voted on it. */
  let { post, onClose }: { post: ThreadItem; onClose: () => void } = $props();
  const edit = useEditPost(() => post);
  const { text, mentionMap } = untrack(() => decodeMentionsForEditing(post.content));
  let part = $state.raw(newPart(text));
  let media = $state.raw(untrack(() => post.media));
  const isEmpty = $derived(!part.text.trim() && media.length === 0 && part.files.length === 0 && !post.poll);
  const ready = $derived(
    !isEmpty && !part.preparing && charsLeft(part.text) >= 0 && !part.files.some((f) => f.problem) && !edit.isPending,
  );
  const close = () => {
    forgetPreviews(part);
    onClose();
  };
</script>

<div class="edit-post">
  <PartFields
    {part}
    onChange={(change) => (part = change(part))}
    mentions={mentionMap}
    label="Edit your post"
    autoFocus
    keptFiles={media.length}
  >
    {#snippet kept()}
      {#each media as m, i (m.media_id)}
        <AttachmentTile
          url={m.url}
          isVideo={isVideo(m.url)}
          name={`photo ${i + 1}`}
          onRemove={() => (media = media.filter((k) => k.media_id !== m.media_id))}
        />
      {/each}
    {/snippet}
  </PartFields>
  {#if edit.isError}
    <Problem>
      Not saved. {errorText(edit.error)}
    </Problem>
  {/if}
  <div class="ask-buttons">
    <button type="button" class="button" {...offWhile(edit.isPending)} onclick={close}> Cancel</button>
    <button
      type="button"
      class="button is-solid"
      {...offWhile(!ready)}
      onclick={() =>
        edit.mutate(
          {
            content: encodeMentions(part.text.trim(), mentionMap),
            files: part.files.map((f) => f.file),
            keepMediaIds: media.map((m) => m.media_id),
          },
          { onSuccess: close },
        )}
    >
      {edit.isPending ? 'Saving' : 'Save'}
    </button>
  </div>
</div>
