'use client';

import Link from 'next/link';
import { ComposerRow } from '@/components/feed/ComposerRow';
import { FeedLinks } from '@/components/feed/FeedLinks';
import { PostList } from '@/components/feed/PostList';
import { Page } from '@/components/layout/Page';
import { User } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useFollowingThreads } from '@/hooks/useFollowingThreads';
import { useMyProfile } from '@/hooks/useMyProfile';

export default function FollowingPage() {
  const feed = useFollowingThreads();
  const { data: me } = useMyProfile();
  const followsSomeone = (me?.following_count ?? 0) > 0;

  return (
    <Page title="Following">
      <FeedLinks />
      <ComposerRow />
      <PostList
        seenIn="following"
        name="following"
        query={feed}
        empty={
          <Empty
            icon={<User size={26} />}
            title={followsSomeone ? 'No posts yet' : 'You do not follow anyone yet'}
            text="Posts from people you follow show here, newest first."
          >
            <Link href="/explore" className="button is-solid">
              Find people
            </Link>
          </Empty>
        }
        end="You are up to date."
      />
    </Page>
  );
}
