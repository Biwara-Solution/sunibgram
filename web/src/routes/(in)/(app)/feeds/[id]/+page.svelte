<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { toast } from 'svelte-sonner';
  import { ApiError } from '#lib/api.ts';
  import PostList from '#lib/components/feed/PostList.svelte';
  import Page from '#lib/components/layout/Page.svelte';
  import PostSkeletons from '#lib/components/post/PostSkeletons.svelte';
  import Ask from '#lib/components/ui/Ask.svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Menu from '#lib/components/ui/Menu.svelte';
  import MenuItem from '#lib/components/ui/MenuItem.svelte';
  import { copyLink } from '#lib/copyLink.ts';
  import { errorText } from '#lib/errorText.ts';
  import { whyInFeed } from '#lib/feedText.ts';
  import { useDeleteFeed, useFeed, useFeedPosts, useSaveFeed } from '#lib/hooks/useFeeds.svelte.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';
  import OthersHead from './OthersHead.svelte';
  import OwnHead from './OwnHead.svelte';
  import type { Opened } from './parts.ts';

  const id = $derived(Number(page.params.id));
  let opened = $state<Opened>();
  const query = useFeed(() => id);
  const feed = $derived(query.data);
  // Asked for together with the feed. The server refuses them for itself.
  const posts = useFeedPosts(
    () => id,
    () => id > 0,
  );
  const remove = useDeleteFeed();
  const share = useSaveFeed();
  const isMine = $derived(feed?.owner_id === auth.user?.id);
  const close = () => {
    opened = undefined;
    remove.reset();
    share.reset();
  };
</script>

{#snippet failed()}
  <Empty icon="AlertTriangle" title="Couldn't load this feed">
    <button type="button" class="button is-solid" onclick={() => void (feed ? posts.refetch() : query.refetch())}>
      Try again
    </button>
  </Empty>
{/snippet}

{#snippet menu()}
  <Menu label="Feed options">
    {#snippet trigger(props)}
      <button {...props} class="icon-button" aria-label="Feed options">
        <Icon name="MoreHorizontal" size={22} />
      </button>
    {/snippet}
    {#if isMine || feed?.added}
      <MenuItem icon="List" onSelect={() => (opened = 'order')}>Order of your feeds</MenuItem>
    {/if}
    {#if feed?.is_public}
      <MenuItem icon="Link2" onSelect={() => copyLink(`/feeds/${id}`)}>Copy link</MenuItem>
    {/if}
    {#if isMine}
      <MenuItem danger icon="Trash2" onSelect={() => (opened = 'delete')}>Delete feed</MenuItem>
    {/if}
  </Menu>
{/snippet}

{#if !id || (query.error instanceof ApiError && query.error.status === 404)}
  <Page title="Feed" back="/">
    <Empty title="No feed here" text="It was deleted, or its owner does not share it.">
      <a href="/" class="button">Back to For you</a>
    </Empty>
  </Page>
{:else if !feed}
  <Page title="Feed" back="/">
    {#if query.error}
      {@render failed()}
    {:else}
      <PostSkeletons />
    {/if}
  </Page>
{:else}
  <Page title={feed.name} back="/" extra={menu} phoneExtra={menu}>
    {#if isMine}
      <OwnHead {feed} onOpen={(value) => (opened = value)} />
    {:else}
      <OthersHead {feed} />
    {/if}
    <PostList
      name={`feed-${id}`}
      seenIn="other"
      query={posts}
      note={(post) => whyInFeed(feed, post.author, post.content)}
      {failed}
    >
      {#snippet empty()}
        <Empty
          title="No posts in this feed yet"
          text={feed.topics.length ? 'Nobody has posted about these topics.' : 'The people in it have not posted.'}
        >
          {#if isMine}
            <button type="button" class="button" onclick={() => (opened = 'edit')}>Edit feed</button>
          {/if}
        </Empty>
      {/snippet}
    </PostList>
    {#if opened === 'edit'}
      {#await import('#lib/components/feed/FeedForm.svelte') then { default: FeedForm }}
        <FeedForm {feed} onDelete={() => (opened = 'delete')} onClose={close} />
      {/await}
    {/if}
    {#if opened === 'order'}
      {#await import('#lib/components/feed/FeedOrder.svelte') then { default: FeedOrder }}
        <FeedOrder onClose={close} />
      {/await}
    {/if}
    {#if opened === 'share'}
      <Ask
        title={`Share ${feed.name}?`}
        text="Anyone with the link can then follow this feed. They see its topics, not who is in it."
        ok="Share and copy link"
        busy={share.isPending}
        error={share.isError ? errorText(share.error, "Couldn't share the feed. Try again.") : undefined}
        onOk={() =>
          share.mutate(
            {
              id,
              name: feed.name,
              topics: feed.topics,
              people: (feed.people ?? []).map((p) => p.user_id),
              is_public: true,
            },
            {
              onSuccess: () => {
                close();
                copyLink(`/feeds/${id}`);
              },
            },
          )}
        onClose={close}
      />
    {/if}
    {#if opened === 'delete'}
      <Ask
        title={`Delete ${feed.name}?`}
        text="Posts stay. Only the feed goes."
        ok="Delete feed"
        danger
        busy={remove.isPending}
        error={remove.isError ? errorText(remove.error, "Couldn't delete the feed. Try again.") : undefined}
        onOk={() =>
          remove.mutate(id, {
            onSuccess: () => {
              toast('Feed deleted');
              void goto('/', { replace: true });
            },
          })}
        onClose={close}
      />
    {/if}
  </Page>
{/if}
