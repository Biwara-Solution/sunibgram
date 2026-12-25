<script lang="ts" module>
  import { ApiError } from '#lib/platform/api/api.ts';
  import PersonRow from '#lib/features/people/PersonRow.svelte';
  import EndlessList from '#lib/ui/list/EndlessList.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import type { PeopleKind } from './api.ts';
  import { usePeopleOf } from './usePeopleOf.svelte.ts';
  import type { FollowUser } from '#lib/features/people/person.ts';

  function relation({ is_following, follows_you, name, username }: FollowUser): string {
    if (follows_you) return is_following ? 'You follow each other' : 'Follows you';
    return name || username;
  }
</script>

<script lang="ts">
  /** The followers of someone, or the people they follow. */
  let { userId, kind, empty: nobody }: { userId: number; kind: PeopleKind; empty: string } = $props();
  const query = usePeopleOf(
    () => userId,
    () => kind,
  );
  const isPrivate = $derived(query.error instanceof ApiError && query.error.status === 403);
</script>

{#snippet failed()}
  <Empty icon="Lock" title="This account is private" text="Only their followers can see this list." />
{/snippet}

<EndlessList {query} id={(person) => person.user_id} class="people" failed={isPrivate ? failed : undefined}>
  {#snippet row(person)}
    <PersonRow
      userId={person.user_id}
      username={person.username}
      avatarUrl={person.avatar_url}
      faculty={person.faculty_name}
      isFollowing={person.is_following}
      text={relation(person)}
    />
  {/snippet}
  {#snippet empty()}<Empty title={nobody} />{/snippet}
</EndlessList>
