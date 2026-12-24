<script lang="ts">
  import { ApiError } from '#lib/platform/api/api.ts';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import PostSkeletons from '#lib/features/posts/view/PostSkeletons.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import { useCommunity } from './useCommunity.svelte.ts';
  import Open from './Open.svelte';
  import PostsAhead from './PostsAhead.svelte';

  let { id }: { id: number } = $props();
  const communityResult = useCommunity(() => (id > 0 ? id : undefined));
  const { data: community, error, refetch } = $derived(communityResult);
  const isGone = $derived(!(id > 0) || (error instanceof ApiError && error.status === 404));
</script>

{#if community?.is_banned}
  <Page title={community.name} back="/communities">
    <Empty icon="Ban" title="You can't join this community" text="An admin banned your account.">
      <a href="/communities" class="button"> Find another community</a>
    </Empty>
  </Page>
{:else if community}
  <Open {community} />
{:else}
  <Page title="Community" back="/communities">
    {#if isGone}
      <Empty title="No community here" text="The link is wrong, or an admin deleted it.">
        <a href="/communities" class="button is-solid"> See all communities</a>
      </Empty>
    {:else if error}
      <Empty icon="AlertTriangle" title="Couldn't load this community">
        <button type="button" class="button is-solid" onclick={() => void refetch()}> Try again</button>
      </Empty>
    {:else}
      <div role="status" aria-label="Loading community">
        <span class="bone" style:height="132px" style:border-radius="0"></span>
        <div class="community-head">
          <span class="bone" style:width="200px" style:height="26px"></span>
          <span class="bone" style:width="150px" style:height="14px" style:margin-top="10px"></span>
          <span class="bone" style:height="44px" style:margin-top="22px" style:border-radius="8px"></span>
        </div>
      </div>
      <PostSkeletons />
      {#if id > 0}
        <PostsAhead {id} />
      {/if}
    {/if}
  </Page>
{/if}
