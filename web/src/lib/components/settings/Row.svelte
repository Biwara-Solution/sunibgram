<script lang="ts" module>
  import { goto } from '$app/navigation';
  import { toast } from 'svelte-sonner';
  import { newPart, prepareFiles } from '#lib/components/compose/parts.ts';
  import PostText from '#lib/components/post/PostText.svelte';
  import Ask from '#lib/components/ui/Ask.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Menu from '#lib/components/ui/Menu.svelte';
  import MenuItem from '#lib/components/ui/MenuItem.svelte';
  import { dayMonth } from '#lib/eventTime.ts';
  import { downloadFile, fetchFile } from '#lib/fetchFile.ts';
  import { useDeletePost, useRestorePost } from '#lib/hooks/useThreadManagement.svelte.ts';
  import { decodeMentionsForEditing } from '#lib/mentions.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import type { ThreadItem } from '#lib/services/threads.ts';
  import { compose } from '#lib/stores/compose.svelte.ts';

  const RULES = { author: 'Archived by you', age: 'Archived by its age', day: '24-hour post' };
</script>

<script lang="ts">
let { post }: { post: ThreadItem } = $props();
const restore = useRestorePost(() => post);
const remove = useDeletePost(() => post);
let deleting = $state(false);
const putBack = () =>
    restore.mutate(undefined, {
      onSuccess: () => toast('Post restored', { action: { label: 'View', onClick: () => goto(`/thread/${post.id}`) } }),
      onError: () => toast.error("Couldn't restore", { action: { label: 'Try again', onClick: putBack } }),
    });
const photos = $derived(post.media.length);
const isDay = $derived(post.archive_rule === 'day');
const postAgain = async () => {
    try {
      const { text, mentionMap } = decodeMentionsForEditing(post.content);
      const files = await prepareFiles(await Promise.all(post.media.map((m) => fetchFile(m.url))));
      compose.open({ again: { part: { ...newPart(text), files }, mentions: mentionMap } });
    } catch {
      toast.error("Couldn't load the photos", { action: { label: 'Try again', onClick: () => void postAgain() } });
    }
  };
const download = () =>
    Promise.all(post.media.map((m) => downloadFile(m.url))).catch(() =>
      toast.error("Couldn't download", { action: { label: 'Try again', onClick: () => void download() } }),
    );
const about = $derived([dayMonth(post.created_at), post.archive_rule && RULES[post.archive_rule]]);
</script>

<div class="archive-row">
  <div>
    <PostText
      text={post.content || post.poll?.question || (photos === 1 ? 'A photo or video' : `${photos} photos or videos`)}
    />
    <p>{about.filter(Boolean).join('. ')}</p>
  </div>
  {#if !isDay}
    <button type="button" class="button is-small" {...offWhile(restore.isPending)} onclick={putBack}> Restore</button>
  {/if}
  <Menu label="Archived post">
    {#snippet trigger(props)}
      <button {...props} class="icon-button" aria-label="Options for this post">
        <Icon name="MoreHorizontal" size={20} />
      </button>
    {/snippet}
    {#if isDay}
      <MenuItem icon="Send" onSelect={() => void postAgain()}>Post again</MenuItem>
    {/if}
    {#if isDay && photos > 0}
      <MenuItem icon="Download" onSelect={() => void download()}>
        {photos > 1 ? 'Download photos' : 'Download photo'}
      </MenuItem>
    {/if}
    {#if isDay}
      <hr />
    {/if}
    <MenuItem danger icon="Trash2" onSelect={() => (deleting = true)}>Delete</MenuItem>
  </Menu>
  {#if deleting}
    <Ask
      danger
      title="Delete this post?"
      text="You cannot undo this."
      ok="Delete post"
      busy={remove.isPending}
      error={remove.isError ? "Couldn't delete the post. Try again." : undefined}
      onOk={() => remove.mutate(undefined, { onSuccess: () => toast('Post deleted') })}
      onClose={() => (deleting = false)}
    />
  {/if}
</div>
