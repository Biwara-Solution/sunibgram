<script lang="ts">
  import PostHead from '#lib/features/posts/view/PostHead.svelte';
  import PostMedia from '#lib/features/posts/media/PostMedia.svelte';
  import { isVideo } from '#lib/features/posts/media/postMedia.ts';
  import PostPhoto from '#lib/features/posts/view/PostPhoto.svelte';
  import PostText from '#lib/features/posts/view/PostText.svelte';
  import DialogShell from '#lib/ui/dialog/DialogShell.svelte';
  import PhotoStage from '#lib/ui/photo/PhotoStage.svelte';
  import type { FeedParentContext, ThreadItem } from '#lib/features/posts/post.ts';
  import { shortTimeAgo, timeAgo } from '#lib/platform/time/time.ts';
  import { exactTime } from '#lib/features/admin/parts.ts';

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
          isVideo: isVideo(m.url),
          alt: `${isVideo(m.url) ? 'Video' : 'Photo'} by ${author.username}`,
          width: m.width,
          height: m.height,
        }))}
        start={photo}
        onClose={() => (photo = undefined)}
      />
    </DialogShell>
  {/if}
</div>
