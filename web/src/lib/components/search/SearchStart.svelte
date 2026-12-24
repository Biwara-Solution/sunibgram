<script lang="ts">
  import { aboutPerson } from '#lib/aboutPerson.ts';
  import PeopleLoading from '#lib/components/shared/PeopleLoading.svelte';
  import PersonRow from '#lib/components/shared/PersonRow.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import { useSuggestedPeople } from '#lib/hooks/useExplore.svelte.ts';
  import { useMyProfile } from '#lib/hooks/useMyProfile.svelte.ts';
  import { useTopics } from '#lib/hooks/useSearch.svelte.ts';

  /** The search page before anyone typed. */
  const myProfileResult = useMyProfile();
  const { data: me } = $derived(myProfileResult);
  const people = useSuggestedPeople(() => 5);
  const topics = useTopics();
  const found = $derived(topics.data?.data ?? []);
</script>

{#if people.isLoading}
  <h2 class="search-title">People you may know</h2>
  <PeopleLoading />
{:else if !people.data?.length && !found.length}
  {#if topics.isLoading}
    <!-- Soon there are topics, or a reason. -->
  {:else if people.isError || topics.isError}
    <Empty icon="AlertTriangle" title="Couldn't load suggestions" text="You can still search.">
      <button
        type="button"
        class="button is-solid"
        onclick={() => {
          void people.refetch();
          void topics.refetch();
        }}
      >
        Try again
      </button>
    </Empty>
  {:else}
    <Empty icon="Search" title="Search Sunibgram" text="Find people, posts, communities and events on campus." />
  {/if}
{:else}
  {#if !!people.data?.length}
    <section>
      <h2 class="search-title">People you may know</h2>
      <ul class="people">
        {#each people.data as person (person.userId)}
          <li>
            <PersonRow
              userId={person.userId}
              username={person.username}
              avatarUrl={person.userProfilePic}
              faculty={person.faculty}
              isFollowing={person.isFollowing}
              text={aboutPerson(person, me?.faculty?.faculty_name)}
            />
          </li>
        {/each}
      </ul>
    </section>
  {/if}
  {#if found.length > 0}
    <section>
      <h2 class="search-title">Talked about on campus {topics.data?.days === 1 ? 'today' : 'this week'}</h2>
      <ul>
        {#each found as { name, posts, faculty } (name)}
          <li>
            <a href={`/explore?q=${encodeURIComponent(`#${name}`)}`} class="topic-row">
              <span>
                <b class="truncate">#{name}</b>
                {posts} posts{faculty ? `, mostly ${faculty}` : ''}
              </span>
              <Icon name="ChevronRight" size={18} />
            </a>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
{/if}
