<script lang="ts">
  import PostHead from '#lib/components/post/PostHead.svelte';
  import PostMedia from '#lib/components/post/PostMedia.svelte';
  import PostPhoto from '#lib/components/post/PostPhoto.svelte';
  import PostText from '#lib/components/post/PostText.svelte';
  import DialogShell from '#lib/components/ui/DialogShell.svelte';
  import PhotoStage from '#lib/components/ui/PhotoStage.svelte';
  import type { FeedParentContext, ThreadItem } from '#lib/services/threads.ts';
  import { shortTimeAgo, timeAgo } from '#lib/utils.ts';
  import { exactTime } from './parts.ts';

  /** A post without buttons: an admin reads it here and does not like or answer it. */
  let { post, line }: { post: ThreadItem | FeedParentContext; line?: boolean } = $props();
  let photo = $state<number>();
  const { author, media, poll } = $derived(post);
</script>

<div class="post-row" data-line={line || undefined}>
  <PostPhoto {author} />
  <div>
    <PostHead
      id={post.id}
      {author}
      community={post.community}
      time={shortTimeAgo(timeAgo(post.created_at))}
      exactTime={exactTime(post.created_at)}
    />
    <PostText text={post.content} full />
    <PostMedia {media} author={author.username} onOpen={(value) => (photo = value)} />
    {#if poll}
      <ul class="adm-poll">
        {#each poll.options as o (o.option_id)}
          <li>
            {#if o.image_url}
              <img src={o.image_url} alt="" width={48} height={48} loading="lazy" />
            {/if}
            {o.label}
          </li>
        {/each}
      </ul>
    {/if}
  </div>
  {#if photo !== undefined}
    <DialogShell label={`Photo by ${author.username}`} class="viewer" onClose={() => (photo = undefined)}>
      <PhotoStage
        photos={media.map((m) => ({
          url: m.url,
          alt: `Photo by ${author.username}`,
          width: m.width,
          height: m.height,
        }))}
        start={photo}
        onClose={() => (photo = undefined)}
      />
    </DialogShell>
  {/if}
</div>
