<script lang="ts">
  import EndlessList from '#lib/components/shared/EndlessList.svelte';
  import PersonRow from '#lib/components/shared/PersonRow.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { dayMonth } from '#lib/eventTime.ts';
  import { useBannedPeople } from '#lib/hooks/useCommunities.svelte.ts';
  import { useLiftBan } from '#lib/hooks/useCommunityMutations.svelte.ts';
  import type { BannedPerson } from '#lib/services/communities.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';

  /** The tab with banned people. Only for admins of the community. */
  let { communityId, enabled }: { communityId: number; enabled: boolean } = $props();
  const lift = useLiftBan(() => communityId);
  const banned = useBannedPeople(
    () => communityId,
    () => enabled,
  );
  const about = ({ banned_by, banned_name, created_at, reason }: BannedPerson) => {
    const by = banned_by === auth.user?.id ? ' by you' : banned_name && ` by ${banned_name}`;
    return `Banned${by}, ${dayMonth(created_at)}${reason && `. ${reason}`}`;
  };
</script>

<p class="feed-intro">Only admins see this list. A banned person cannot join, ask to join or post here.</p>
<EndlessList
  query={banned}
  class="people is-banned"
  id={(person) => person.user_id}
>
  {#snippet row(person)}
    <PersonRow
      userId={person.user_id}
      username={person.username}
      avatarUrl={person.avatar_url}
      faculty={person.faculty}
      isFollowing={false}
      text={about(person)}
    >
      {#snippet action()}
        <button
          type="button"
          class="button is-small"
          aria-label={`Lift ban of ${person.username}`}
          onclick={() => !lift.isPending && lift.mutate(person)}
        >
          Lift ban
        </button>
      {/snippet}
    </PersonRow>
  {/snippet}{#snippet empty()}
    <Empty title="No one is banned" />
  {/snippet}
</EndlessList>
