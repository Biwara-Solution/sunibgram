<script lang="ts">
  import FeedLinks from '#lib/components/feed/FeedLinks.svelte';
  import Page from '#lib/components/layout/Page.svelte';
  import PostSkeletons from '#lib/components/post/PostSkeletons.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import { useMyProfile } from '#lib/hooks/useMyProfile.svelte.ts';
  import FacultyFeed from './FacultyFeed.svelte';

  const me = useMyProfile();
  const faculty = $derived(me.data?.faculty);
</script>

<Page title="My faculty">
  <FeedLinks />
  {#if faculty}
    <FacultyFeed id={faculty.faculty_id} name={faculty.faculty_name} />
  {:else if me.isError}
    <Empty title="Couldn't load your faculty">
      <button type="button" class="button is-solid" onclick={() => void me.refetch()}>Try again</button>
    </Empty>
  {:else if me.data}
    <Empty title="Your account has no faculty" text="An admin can add it. Send us feedback from the menu." />
  {:else}
    <PostSkeletons />
  {/if}
</Page>
