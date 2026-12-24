<script lang="ts">
  import PostSkeletons from '#lib/components/post/PostSkeletons.svelte';
  import { useFoundPeople } from '#lib/hooks/useSearch.svelte.ts';
  import Person from './Person.svelte';
  import Posts from './Posts.svelte';

  /** The first few people, then the posts with the most reactions. */
  let { q }: { q: string } = $props();
  const people = useFoundPeople(() => q);
  const all = $derived(people.data?.pages[0].data ?? []);
</script>

{#if people.isLoading}
  <PostSkeletons />
{:else}
  {#if all.length > 0}
    <section>
      <header class="search-title">
        <h2>People</h2>
        {#if all.length > 3}
          <a
            data-sveltekit-replacestate
            data-sveltekit-reset="false"
            href={`/explore?q=${encodeURIComponent(q)}&tab=people`}
            class="button is-plain is-small"
          >
            See all people
          </a>
        {/if}
      </header>
      <ul class="people">
        {#each all.slice(0, 3) as person (person.userId)}
          <li>
            <Person {person} {q} />
          </li>
        {/each}
      </ul>
      <h2 class="search-title">Posts</h2>
    </section>
  {/if}
  <Posts sort="top" {q} filters={{}} />
{/if}
