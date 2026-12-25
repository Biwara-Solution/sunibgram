<script lang="ts">
  import { ApiError } from '#lib/platform/api/api.ts';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useMyProfile } from '#lib/features/people/my-profile/useMyProfile.svelte.ts';
  import { useProfile } from './useProfile.svelte.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import OtherProfile from './OtherProfile.svelte';
  import OwnProfile from './OwnProfile.svelte';
  import PostsAhead from './PostsAhead.svelte';
  import ProfileSkeleton from './ProfileSkeleton.svelte';

  let { userId }: { userId: number } = $props();
  const isOwn = $derived(auth.user?.id === userId);
  const mine = useMyProfile();
  const theirs = useProfile(() => (isOwn ? undefined : userId));
  const { data: user, error, refetch } = $derived(isOwn ? mine : theirs);
  const gone = $derived(!(userId > 0) || (error instanceof ApiError && error.status === 404));
</script>

{#if user}
  {#if isOwn}
    <OwnProfile {user} />
  {:else}
    <OtherProfile {user} />
  {/if}
{:else}
  <Page title="Profile" back={isOwn ? undefined : '/'}>
    {#if gone}
      <Empty title="No account here" text="The link is wrong, or the account was deleted.">
        <a href="/explore" class="button"> Search for someone</a>
      </Empty>
    {:else if error}
      <Empty icon="AlertTriangle" title="Couldn't load this profile">
        <button type="button" class="button is-solid" onclick={() => void refetch()}> Try again</button>
      </Empty>
    {:else}
      <ProfileSkeleton />
      <PostsAhead {userId} />
    {/if}
  </Page>
{/if}
