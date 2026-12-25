<script lang="ts">
  import EndlessList from '#lib/ui/list/EndlessList.svelte';
  import PersonRow from '#lib/features/people/PersonRow.svelte';
  import { useCommunityPeople } from '#lib/features/communities/members/useCommunityPeople.svelte.ts';
  import type { Community } from '#lib/features/communities/community.ts';

  let { community }: { community: Community } = $props();
  const admins = useCommunityPeople(
    () => community.community_id,
    () => 'ADMIN',
  );
</script>

{#if !!community.rules?.length}
  <section class="community-rules">
    <h2>Rules</h2>
    <ol>
      {#each community.rules as rule (rule.id)}
        <li>{rule.text}</li>
      {/each}
    </ol>
  </section>
{/if}
<h2 class="search-title">Admins</h2>
<EndlessList query={admins} class="people" id={(person) => person.user_id}>
  {#snippet empty()}{/snippet}
  {#snippet row(person)}
    <PersonRow
      userId={person.user_id}
      username={person.username}
      avatarUrl={person.avatar_url}
      faculty={person.faculty}
      isFollowing={person.is_following}
      text="Admin"
    />
  {/snippet}
</EndlessList>
