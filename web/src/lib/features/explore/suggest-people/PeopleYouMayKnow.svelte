<script lang="ts">
  import { aboutPerson } from '#lib/features/people/aboutPerson.ts';
  import PersonRow from '#lib/features/people/PersonRow.svelte';
  import { useSuggestedPeoplePreview } from './useSuggestedPeople.svelte.ts';
  import { useMyProfile } from '#lib/features/people/my-profile/useMyProfile.svelte.ts';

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
