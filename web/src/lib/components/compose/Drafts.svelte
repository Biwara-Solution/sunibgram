<script lang="ts">
  import { untrack } from 'svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Modal from '#lib/components/ui/Modal.svelte';
  import { deleteDraft, readDrafts, type Draft } from '#lib/drafts.ts';

  function savedOn(savedAt: number): string {
    const date = new Date(savedAt);
    return date.toDateString() === new Date().toDateString()
      ? `Today, ${date.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' })}`
      : date.toLocaleDateString('en-GB', { day: 'numeric', month: 'short' });
  }

  interface DraftsProps {
    userId: number;
    onPick: (draft: Draft) => void;
    onClose: () => void;
  }
  let { userId, onPick, onClose }: DraftsProps = $props();
  let drafts = $state.raw(untrack(() => readDrafts(userId)));
</script>

<Modal title="Drafts" closeLabel="Back" width={480} {onClose}>
  {#if drafts.length === 0}
    <Empty title="No drafts" text="Close a post before you send it, and you can keep it here." />
  {:else}
    <ul class="draft-list">
      {#each drafts as draft (draft.id)}
        {const text = $derived(draft.parts.map((p) => p.text.trim()).find(Boolean) ?? 'Poll')}
        <li>
          <button type="button" onclick={() => onPick(draft)}>
            <span class="truncate">{text}</span>
            <span>{savedOn(draft.savedAt)}</span>
          </button>
          <button
            type="button"
            class="icon-button"
            aria-label={`Delete draft: ${text.slice(0, 40)}`}
            onclick={() => {
              deleteDraft(userId, draft.id);
              drafts = readDrafts(userId);
            }}
          >
            <Icon name="Trash2" size={20} />
          </button>
        </li>
      {/each}
    </ul>
    <p class="list-note">Drafts stay on this device, without photos.</p>
  {/if}
</Modal>
