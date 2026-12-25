<script lang="ts">
  import PickPeople from '#lib/features/messages/open-chat/PickPeople.svelte';
  import type { Person } from '#lib/features/messages/open-chat/pickPeople.ts';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import type { AskProps } from './addColumn.ts';

  let { onAdd, onClose }: AskProps = $props();
  let chosen = $state<Person[]>([]);
</script>

<Modal title="Add a profile" closeLabel="Cancel" width={460} {onClose}>
  {#snippet action()}
    <button
      type="button"
      class="button is-solid is-small"
      disabled={chosen.length === 0}
      onclick={() => onAdd({ kind: 'profile', value: String(chosen[0].id), name: chosen[0].username })}
    >
      Add
    </button>
  {/snippet}
  <!-- One person per column, so a new choice replaces the last one. -->
  <PickPeople label="Person" {chosen} onChange={(people) => (chosen = people.slice(-1))} />
</Modal>
