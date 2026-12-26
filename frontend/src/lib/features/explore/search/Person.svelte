<script lang="ts">
  import { aboutPerson } from '#lib/features/people/aboutPerson.ts';
  import PersonRow from '#lib/features/people/PersonRow.svelte';
  import type { ExplorePerson } from '#lib/features/explore/found.ts';

  let { person, q }: { person: ExplorePerson; q: string } = $props();
  const has = (text: string) => text.toLowerCase().includes(q.replace(/^@/, '').toLowerCase());
</script>

<PersonRow
  userId={person.userId}
  username={person.username}
  avatarUrl={person.userProfilePic}
  faculty={person.faculty}
  isFollowing={person.isFollowing}
  text={has(person.name) && !has(person.username) ? person.name : aboutPerson(person)}
/>
