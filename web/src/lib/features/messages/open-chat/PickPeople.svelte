<script lang="ts">
  import { untrack } from 'svelte';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import FacultyTag from '#lib/features/people/faculty/FacultyTag.svelte';
  import PeopleLoading from '#lib/ui/state/PeopleLoading.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { useCommunityPeople } from '#lib/features/communities/members/useCommunityPeople.svelte.ts';
  import { usePeopleOf } from '#lib/features/people/list-followers/usePeopleOf.svelte.ts';
  import { useFoundPeople } from '#lib/features/explore/search/useSearch.svelte.ts';
  import { useDebouncedValue } from '#lib/platform/lists/debounced.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import type { Person } from './pickPeople.ts';

  interface PickPeopleProps {
    label?: string;
    /** Shows only this many people until the reader asks for more. */
    first?: number;
    chosen: Person[];
    onChange: (chosen: Person[]) => void;
    /** People who are in the group already. */
    leaveOut?: number[];
    /** Starts with the members of this community. A private one shows nobody else. */
    community?: { id: number; isPrivate: boolean };
  }
  /** A search field and the people to choose. It starts with those the reader follows, or with a community. */
  let { label = 'To', first, chosen, onChange, leaveOut = [], community }: PickPeopleProps = $props();
  const myId = $derived(auth.user?.id ?? 0);
  let text = $state('');
  let short = $state(untrack(() => !!first));
  const words = useDebouncedValue(
    () => text.trim(),
    () => 200,
  );
  const following = usePeopleOf(
    () => (community ? 0 : myId),
    () => 'following',
  );
  const inCommunity = $derived(!!community && (community.isPrivate || !words.current));
  const members = useCommunityPeople(
    () => (inCommunity ? community!.id : 0),
    () => undefined,
    () => words.current,
  );
  const found = useFoundPeople(() => (inCommunity ? '' : words.current));
  const query = $derived(inCommunity ? members : words.current ? found : following);
  const people: Person[] = $derived(
    inCommunity
      ? (members.data?.pages.flatMap((p) => p.data) ?? []).map((p) => ({
          id: p.user_id,
          username: p.username,
          avatarUrl: p.avatar_url,
          faculty: p.faculty,
        }))
      : words.current
        ? (found.data?.pages.flatMap((p) => p.data) ?? []).map((p) => ({
            id: p.userId,
            username: p.username,
            avatarUrl: p.userProfilePic,
            faculty: p.faculty,
          }))
        : (following.data?.pages.flatMap((p) => p.data) ?? []).map((p) => ({
            id: p.user_id,
            username: p.username,
            avatarUrl: p.avatar_url,
            faculty: p.faculty_name,
          })),
  );
  const isChosen = (person: Person) => chosen.some((c) => c.id === person.id);
  // Chosen people stay in reach when the search shows others.
  const all = $derived(
    [...chosen.filter((c) => !people.some((p) => p.id === c.id)), ...people].filter(
      (p) => p.id !== myId && !leaveOut.includes(p.id),
    ),
  );
  const shown = $derived(short ? all.filter((p, i) => i < first! || isChosen(p)) : all);
</script>

<div class="pick-people">
  <label class="field">
    {label}
    <input
      data-autofocus
      type="search"
      autocomplete="off"
      placeholder="Name or username"
      value={text}
      oninput={(e) => (text = e.currentTarget.value)}
    />
  </label>
  {#each shown as person (person.id)}
    <label class="pick-row">
      <Avatar username={person.username} avatarUrl={person.avatarUrl} size={36} />
      <span class="truncate">{person.username}</span>
      <FacultyTag name={person.faculty} />
      <input
        type="checkbox"
        checked={isChosen(person)}
        onchange={() => onChange(isChosen(person) ? chosen.filter((c) => c.id !== person.id) : [...chosen, person])}
      />
    </label>
  {/each}
  {#if query.isLoading}
    <PeopleLoading />
  {:else if query.isError}
    <Problem retry={() => void query.refetch()}>
      Couldn't load people.
    </Problem>
  {:else if shown.length === 0}
    <p role="status" class="pick-note">
      {words.current ? 'No one with that name' : 'Search for someone by name or username.'}
    </p>
  {/if}
  {#if shown.length < all.length || query.hasNextPage}
    <button
      type="button"
      class="button is-small"
      {...offWhile(query.isFetchingNextPage)}
      onclick={() => (shown.length < all.length ? (short = false) : void query.fetchNextPage())}
    >
      Show more
    </button>
  {/if}
</div>
