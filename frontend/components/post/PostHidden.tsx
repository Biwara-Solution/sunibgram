import Link from 'next/link';
import { Lock } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import type { HiddenPost } from '@/lib/services/threads';

/** Why the reader cannot open a post, and what they can do about it. */
export function PostHidden({ hidden }: { hidden: HiddenPost }) {
  const { reason, username, community_name: community } = hidden;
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
