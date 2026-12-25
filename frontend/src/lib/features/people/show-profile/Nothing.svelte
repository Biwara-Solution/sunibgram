<script lang="ts" module>
  import Empty from '#lib/ui/state/Empty.svelte';
  import type { ProfileList } from './useProfilePosts.svelte.ts';
  import type { UserProfile } from '#lib/features/people/profile.ts';
  import { compose } from '#lib/features/posts/create-post/compose.svelte.ts';

  const NOTHING: Record<ProfileList | 'media', { title: string; own: string; other: string }> = {
    threads: {
      title: 'Nothing here yet',
      own: 'Your posts show here. The first one can be a question.',
      other: 'has not posted yet.',
    },
    replies: {
      title: 'No replies yet',
      own: 'Your replies to other posts show here.',
      other: 'has not replied to a post yet.',
    },
    reposts: { title: 'No reposts yet', own: 'Posts you repost show here.', other: 'has not reposted anything yet.' },
    media: {
      title: 'No photos yet',
      own: 'When you post photos or video, they show here.',
      other: 'has not posted photos or video yet.',
    },
  };
</script>

<script lang="ts">
  let { list, user, isOwn }: { list: ProfileList | 'media'; user: UserProfile; isOwn?: boolean } = $props();
  const { title, own, other } = $derived(NOTHING[list]);
</script>

{#snippet write()}
  <button type="button" class="button is-solid" onclick={() => compose.open()}>Write a post</button>
{/snippet}

<Empty
  icon={list === 'media' ? 'ImageIcon' : undefined}
  {title}
  text={isOwn ? own : `${user.username} ${other}`}
  children={isOwn && list === 'threads' ? write : undefined}
/>
