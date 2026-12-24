<script lang="ts" module>
  import { ApiError } from '#lib/api.ts';
  import PeopleLoading from '#lib/components/shared/PeopleLoading.svelte';
  import PersonRow from '#lib/components/shared/PersonRow.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { useInfiniteScroll } from '#lib/hooks/useInfiniteScroll.svelte.ts';
  import { usePeopleOf, type PeopleKind } from '#lib/hooks/usePeopleOf.svelte.ts';
  import type { FollowUser } from '#lib/services/follows.ts';

  function relation({ is_following, follows_you, name, username }: FollowUser): string {
    if (follows_you) return is_following ? 'You follow each other' : 'Follows you';
    return name || username;
  }
</script>

<script lang="ts">
  /** The followers of someone, or the people they follow. */
  let { userId, kind, empty }: { userId: number; kind: PeopleKind; empty: string } = $props();
  const peopleOfResult = usePeopleOf(
    () => userId,
    () => kind,
  );
  const { data, error, refetch, hasNextPage, isFetchingNextPage, fetchNextPage } = $derived(peopleOfResult);
  const edge = useInfiniteScroll(() => ({
    enabled: !!data && !error,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: () => void fetchNextPage(),
  }));
  const people = $derived(data?.pages.flatMap((page) => page.data) ?? []);
</script>

{#if !data}
  {#if error instanceof ApiError && error.status === 403}
    <Empty icon="Lock" title="This account is private" text="Only their followers can see this list." />
  {:else if error}
    <Empty icon="AlertTriangle" title="Couldn't load this list">
      <button type="button" class="button is-solid" onclick={() => void refetch()}>Try again</button>
    </Empty>
  {:else}
    <PeopleLoading />
  {/if}
{:else if people.length === 0}
  <Empty title={empty} />
{:else}
  <ul class="people">
    {#each people as person (person.user_id)}
      <li>
        <PersonRow
          userId={person.user_id}
          username={person.username}
          avatarUrl={person.avatar_url}
          faculty={person.faculty_name}
          isFollowing={person.is_following}
          text={relation(person)}
        />
      </li>
    {/each}
  </ul>
  <div {@attach edge}></div>
  {#if error}
    <p role="alert" class="list-note">
      Couldn't load more.
      <button type="button" class="link" onclick={() => void fetchNextPage()}> Try again</button>
    </p>
  {/if}
{/if}
