<script lang="ts">
  import { aboutPerson } from '#lib/features/people/aboutPerson.ts';
  import PersonRow from '#lib/features/people/PersonRow.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { usePeopleHints } from './useSearch.svelte.ts';
  import { useDebouncedValue } from '#lib/platform/lists/debounced.svelte.ts';

  let { words, onSearch }: { words: string; onSearch: (words: string) => void } = $props();
  const slowWords = useDebouncedValue(
    () => words,
    () => 200,
  );
  const peopleHintsResult = usePeopleHints(() => slowWords.current);
  const { data } = $derived(peopleHintsResult);
</script>

<section aria-label="Suggestions">
  <ul class="people">
    {#each data?.data ?? [] as person (person.userId)}
      <li>
        <PersonRow
          userId={person.userId}
          username={person.username}
          avatarUrl={person.userProfilePic}
          faculty={person.faculty}
          isFollowing={person.isFollowing}
          text={aboutPerson(person)}
        />
      </li>
    {/each}
  </ul>
  <button type="button" class="topic-row" onclick={() => onSearch(words)}>
    <span> <b class="truncate">{words}</b>Search posts for this word</span>
    <Icon name="ChevronRight" size={18} />
  </button>
</section>
