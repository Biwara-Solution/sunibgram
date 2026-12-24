<script lang="ts">
  import PostList from '#lib/components/feed/PostList.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { useFacultyThreads } from '#lib/hooks/useFacultyThreads.svelte.ts';

  let { id, name }: { id: number; name: string } = $props();
  const feed = useFacultyThreads(() => id);
</script>

<p class="feed-intro">
  Public posts by students of {name}, newest first. Your faculty comes from your account and cannot be changed here.
</p>
<PostList seenIn="faculty" name="faculty" query={feed}>
  {#snippet end()}That is everything from your faculty.{/snippet}
  {#snippet empty()}
    <Empty title="No posts yet" text="Nobody in your faculty has posted. Yours can be the first." />
  {/snippet}
</PostList>
