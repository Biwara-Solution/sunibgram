'use client';

import Link from 'next/link';
import { Clock, Lock } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import type { HiddenPost } from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';

/** Why the reader cannot open a post, and what they can do about it. */
export function PostHidden({ hidden }: { hidden: HiddenPost }) {
  const myId = useAuthStore((s) => s.user?.id);
  const { reason, username, community_name: community } = hidden;
  if (reason === 'ended') {
    const mine = hidden.user_id === myId;
    return (
      <Empty
        title="This post is gone"
        text={mine ? 'It was up for 24 hours. You find it in your archive.' : 'It was up for 24 hours.'}
        icon={<Clock size={26} />}
      >
        <Link href={mine ? '/settings/archive' : '/'} className="button is-solid">
          {mine ? 'Open your archive' : 'Back to Home'}
        </Link>
      </Empty>
    );
  }
  const { title, text, href, link } = {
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
  }[reason];
  return (
    <Empty title={title} text={text} icon={<Lock size={26} />}>
      <Link href={href} className="button is-solid">
        {link}
      </Link>
    </Empty>
  );
}
