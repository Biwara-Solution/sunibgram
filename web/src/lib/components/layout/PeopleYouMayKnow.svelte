<script lang="ts">
  import { aboutPerson } from '#lib/aboutPerson.ts';
  import PersonRow from '#lib/components/shared/PersonRow.svelte';
  import { useSuggestedPeoplePreview } from '#lib/hooks/useExplore.svelte.ts';
  import { useMyProfile } from '#lib/hooks/useMyProfile.svelte.ts';

  const myProfileResult = useMyProfile();
  const { data: me } = $derived(myProfileResult);
  const suggestedPeoplePreviewResult = useSuggestedPeoplePreview();
  const { data: people = [] } = $derived(suggestedPeoplePreviewResult);
</script>

{#if people.length > 0}
  <section>
    <h2>People you may know</h2>
    {#each people as person (person.userId)}
      <PersonRow
        userId={person.userId}
        username={person.username}
        avatarUrl={person.userProfilePic}
        faculty={person.faculty}
        isFollowing={person.isFollowing}
        text={aboutPerson(person, me?.faculty?.faculty_name)}
      />
    {/each}
  </section>
{/if}
