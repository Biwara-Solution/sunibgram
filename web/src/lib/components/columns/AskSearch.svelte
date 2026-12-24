<script lang="ts">
  import Modal from '#lib/components/ui/Modal.svelte';
  import type { AskProps } from './addColumn.ts';

  let { onAdd, onClose }: AskProps = $props();
  let words = $state('');
  const value = $derived(words.trim());
</script>

<Modal title="Add a search" width={420} {onClose}>
  <form
    class="search-filters"
    onsubmit={(e) => {
      e.preventDefault();
      if (value) onAdd({ kind: 'search', value });
    }}
  >
    <label class="field">
      <b>Words</b>
      <input
        value={words}
        oninput={(e) => (words = e.currentTarget.value)}
        maxlength={100}
        autocomplete="off"
        data-autofocus
      />
      <small>The column shows the newest posts with these words.</small>
    </label>
    <div>
      <button type="submit" class="button is-solid" disabled={!value}>Add column</button>
    </div>
  </form>
</Modal>
