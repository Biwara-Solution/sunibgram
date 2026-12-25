<script lang="ts">
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import { useInCollection } from './useInCollection.svelte.ts';
  import { useSavedPosts } from '#lib/features/collections/list-saved/useCollections.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { postIdOf } from '#lib/features/posts/threadCache.ts';

  interface ChoosePostsProps {
    collectionId: number;
    /** Posts that are already in the collection. */
    has: Set<number>;
    onClose: () => void;
  }
  /** Saved posts to put in a collection. */
  let { collectionId, has, onClose }: ChoosePostsProps = $props();
  const saved = useSavedPosts();
  const put = useInCollection();
  let chosen = $state<number[]>([]);
  const posts = $derived(
    (saved.data?.pages.flatMap((page) => page.data) ?? []).filter((post) => !has.has(postIdOf(post))),
  );
  const add = () => {
    chosen.forEach((postId) => put.mutate({ collectionId, postId, on: true }));
    onClose();
  };
</script>

<Modal title="Add saved posts" closeLabel="Cancel" width={480} {onClose}>
  {#snippet footer()}
    <button type="button" class="button is-solid" disabled={chosen.length === 0} onclick={add}>
      {chosen.length > 1 ? `Add ${chosen.length} posts` : 'Add post'}
    </button>
  {/snippet}
  {#if saved.isPending}
    <span class="bone" style:height="180px" style:margin="20px"></span>
  {/if}
  {#if saved.isError}
    <p role="alert" class="list-note">
      Couldn't load saved posts.
      <button type="button" class="link" onclick={() => void saved.refetch()}>Try again</button>
    </p>
  {/if}
  {#if saved.isSuccess && posts.length === 0 && !saved.hasNextPage}
    <p class="list-note">
      {has.size > 0 ? 'Every saved post is in this collection.' : 'Save a post first. Tap the bookmark under it.'}
    </p>
  {/if}
  {#each posts as post (post.id)}
    <label class="choose-post">
      <span>
        <b>{post.author.username}</b>
        <span class="truncate">{post.content || 'Photo or video'}</span>
      </span>
      <input
        type="checkbox"
        checked={chosen.includes(postIdOf(post))}
        onchange={(e) => {
          const id = postIdOf(post);
          chosen = e.currentTarget.checked ? [...chosen, id] : chosen.filter((other) => other !== id);
        }}
      />
    </label>
  {/each}
  {#if saved.hasNextPage}
    <p class="list-note">
      <button
        type="button"
        class="button is-small"
        {...offWhile(saved.isFetching)}
        onclick={() => void saved.fetchNextPage()}
      >
        Show more
      </button>
    </p>
  {/if}
</Modal>
