<script lang="ts">
  import PersonRow from '#lib/components/shared/PersonRow.svelte';
  import { useAccountAction } from '#lib/hooks/useAccountAction.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import type { Person } from '#lib/services/follows.ts';
  import { LISTS, type Kind } from './blockedAndMuted.ts';

  let { person, kind }: { person: Person; kind: Kind } = $props();
  const account = useAccountAction(
    () => person.user_id,
    () => person.username,
  );
  const undo = $derived(LISTS[kind].undo);
</script>

<PersonRow
  userId={person.user_id}
  username={person.username}
  avatarUrl={person.avatar_url}
  faculty={person.faculty_name}
  isFollowing={false}
  text={person.name ?? ''}
>
  {#snippet action()}
    <button
      type="button"
      class="button is-small"
      aria-label={`${undo} ${person.username}`}
      {...offWhile(account.isPending)}
      onclick={() => account.act({ kind, on: false })}
    >
      {undo}
    </button>
  {/snippet}
</PersonRow>
