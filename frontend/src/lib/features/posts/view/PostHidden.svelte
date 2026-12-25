<script lang="ts">
  import Empty from '#lib/ui/state/Empty.svelte';
  import type { HiddenPost } from '#lib/features/posts/post.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';

  /** Why the reader cannot open a post, and what they can do about it. */
  let { hidden }: { hidden: HiddenPost } = $props();
  const { reason, username, community_name: community } = $derived(hidden);
  const mine = $derived(hidden.user_id === auth.user?.id);
  const { title, text, href, link } = $derived(
    {
      ended: {
        title: 'This post is gone',
        text: mine ? 'It was up for 24 hours. You find it in your archive.' : 'It was up for 24 hours.',
        href: mine ? '/settings/archive' : '/',
        link: mine ? 'Open your archive' : 'Back to Home',
      },
      private: {
        title: 'This account is private',
        text: `Follow ${username} to see this post.`,
        href: `/profile/${hidden.user_id}`,
        link: `Go to ${username}`,
      },
      members: {
        title: 'Members only',
        text: `This post is in ${community}. Join to read it.`,
        href: `/communities/${hidden.community_id}`,
        link: 'See the community',
      },
      banned: {
        title: "You can't see this post",
        text: `It is in ${community}. An admin there banned your account.`,
        href: '/communities',
        link: 'Find another community',
      },
      muted: {
        title: `You muted ${username}`,
        text: 'Unmute them on their profile to see this post.',
        href: `/profile/${hidden.user_id}`,
        link: `Go to ${username}`,
      },
    }[reason],
  );
</script>

<Empty {title} {text} icon={reason === 'ended' ? 'Clock' : 'Lock'}>
  <a {href} class="button is-solid">{link}</a>
</Empty>
