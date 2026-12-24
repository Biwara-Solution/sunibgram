<script lang="ts">
  import PeopleLoading from '#lib/components/shared/PeopleLoading.svelte';
  import PersonRow from '#lib/components/shared/PersonRow.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { useJoinRequests } from '#lib/hooks/useCommunities.svelte.ts';
  import { useAnswerJoinRequest } from '#lib/hooks/useCommunityMutations.svelte.ts';
  import { timeAgo } from '#lib/utils.ts';

  let { id }: { id: number } = $props();
  const joinRequestsResult = useJoinRequests(
    () => id,
    () => true,
  );
  const { data: people, isError, refetch } = $derived(joinRequestsResult);
  const answer = useAnswerJoinRequest(() => id);
</script>

{#if !people}
  {#if !isError}
    <PeopleLoading />
  {:else}
    <Empty icon="AlertTriangle" title="Couldn't load the requests">
      <button type="button" class="button is-solid" onclick={() => void refetch()}> Try again</button>
    </Empty>
  {/if}
{:else if people.length === 0}
  <Empty title="No requests" text="People who ask to join show here and in your Activity." />
{:else}
  <ul class="people">
    {#each people as person (person.user_id)}
      <li>
        <PersonRow
          userId={person.user_id}
          username={person.username}
          avatarUrl={person.avatar_url}
          faculty={person.faculty}
          isFollowing={false}
          text={`Asked ${timeAgo(person.created_at)}`}
        >
          {#snippet action()}
            <button
              type="button"
              class="button is-solid is-small"
              aria-label={`Accept ${person.username}`}
              onclick={() => answer.mutate({ person, accept: true })}
            >
              Accept
            </button>
            <button
              type="button"
              class="button is-small"
              aria-label={`Decline ${person.username}`}
              onclick={() => answer.mutate({ person, accept: false })}
            >
              Decline
            </button>
          {/snippet}
        </PersonRow>
      </li>
    {/each}
  </ul>
{/if}
