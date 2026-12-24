<script lang="ts">
  import PostText from '#lib/components/post/PostText.svelte';
  import Avatar from '#lib/components/shared/Avatar.svelte';
  import type { ReportDetail } from '#lib/services/admin.ts';
  import ReadPost from './ReadPost.svelte';

  let { report }: { report: ReportDetail } = $props();
  const { post, person, about, text } = $derived(report);
</script>

{#if post}
  <div class="adm-frame adm-post">
    {#if post.parent_context}
      <ReadPost post={post.parent_context} line />
    {/if}
    <ReadPost {post} />
  </div>
{:else}
  <div class="adm-frame adm-post">
    {#if person}
      <div class="adm-person">
        <Avatar username={person.username} avatarUrl={person.avatar_url} size={36} />
        <a href={`/profile/${person.user_id}`} class="adm-open">{person.username}</a>
      </div>
    {:else}
      <p>The account is gone.</p>
    {/if}
    {#if about !== 'person'}
      {#if text}
        <PostText {text} full />
      {/if}
      <p class="adm-note">This {about} is gone. {text ? 'The text was kept with the report.' : 'It had no text.'}</p>
    {/if}
  </div>
{/if}
