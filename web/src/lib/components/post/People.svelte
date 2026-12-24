<script lang="ts" module>
  import EndlessList from '#lib/components/shared/EndlessList.svelte';
  import PersonRow from '#lib/components/shared/PersonRow.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import type { Reaction } from '#lib/services/threads.ts';
  import { useReactions } from './postActivity.svelte.ts';

  function what({ liked, reposted }: Reaction): string {
    if (liked && reposted) return 'Liked and reposted';
    return liked ? 'Liked' : 'Reposted';
  }
</script>

<script lang="ts">
  let {
    postId,
    kind,
    query,
  }: { postId: number; kind: '' | 'likes' | 'reposts'; query?: ReturnType<typeof useReactions> } = $props();
  const own = useReactions(
    () => postId,
    () => kind,
    () => !query,
  );
</script>

<EndlessList class="people" query={query ?? own} id={(person) => person.user_id}>
  {#snippet row(person)}
    <PersonRow
      userId={person.user_id}
      username={person.username}
      avatarUrl={person.avatar_url}
      faculty={person.faculty_name}
      isFollowing={person.is_following}
      text={kind ? person.name || person.username : what(person)}
    />
  {/snippet}{#snippet empty()}
    <Empty title="Nobody to show" text="Likes and reposts show here." />
  {/snippet}
</EndlessList>
