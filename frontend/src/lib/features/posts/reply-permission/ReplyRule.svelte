<script lang="ts">
  import { toast } from 'svelte-sonner';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { useReplyPermission } from './useReplyPermission.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { REPLY_CHOICES } from './api.ts';
  import type { ThreadItem } from '#lib/features/posts/post.ts';

  /** Changes who can reply after posting. Replies that are already there stay. */
  let { post, onClose }: { post: ThreadItem; onClose: () => void } = $props();
  const save = useReplyPermission(() => post);
  const now = $derived(post.reply_permission || REPLY_CHOICES[0].value);
  let choice = $derived(now);
</script>

<Modal title="Who can reply" width={420} {onClose}>
  {#snippet footer()}
    <button
      type="button"
      class="button is-solid"
      style:width="100%"
      {...offWhile(choice === now || save.isPending)}
      onclick={() =>
        save.mutate(choice, {
          onSuccess: () => {
            onClose();
            toast(REPLY_CHOICES.find((c) => c.value === choice)!.label);
          },
        })}
    >
      Save
    </button>
  {/snippet}
  <div style:padding="16px 20px">
    <fieldset class="choices">
      <legend class="sr-only">Who can reply</legend>
      {#each REPLY_CHOICES as { value, label } (value)}
        <label class="choice">
          <input type="radio" name="replies" {value} checked={choice === value} onchange={() => (choice = value)} />
          {label}
        </label>
      {/each}
    </fieldset>
    {#if save.isError}
      <Problem>Couldn't save. Try again.</Problem>
    {/if}
  </div>
</Modal>
