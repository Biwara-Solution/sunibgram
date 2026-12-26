<script lang="ts">
  import { aboutPerson } from '#lib/features/people/aboutPerson.ts';
  import PeopleLoading from '#lib/ui/state/PeopleLoading.svelte';
  import PersonRow from '#lib/features/people/PersonRow.svelte';
  import { useSuggestedPeoplePreview } from './useSuggestedPeople.svelte.ts';
  import { useMyProfile } from '#lib/features/people/my-profile/useMyProfile.svelte.ts';

  const myProfileResult = useMyProfile();
  const { data: me } = $derived(myProfileResult);
  const suggestedPeoplePreviewResult = useSuggestedPeoplePreview();
  const { data: people = [], isPending } = $derived(suggestedPeoplePreviewResult);
</script>

{#if isPending || people.length > 0}
  <section>
    <h2>People you may know</h2>
    {#if isPending}
      <PeopleLoading />
    {/if}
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
