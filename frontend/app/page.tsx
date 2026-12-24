'use client';

import Link from 'next/link';
import { ComposerRow } from '@/components/feed/ComposerRow';
import { FeedLinks } from '@/components/feed/FeedLinks';
import { HomeMenu } from '@/components/feed/HomeMenu';
import { PostList } from '@/components/feed/PostList';
import { Page } from '@/components/layout/Page';
import { Users } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useFeedFromTop } from '@/hooks/useFeedFromTop';
import { useFeedNewCount } from '@/hooks/useFeedNewCount';
import { useThreads } from '@/hooks/useThreads';

export default function HomePage() {
  const feed = useThreads();
  const newPosts = useFeedNewCount(feed.data?.pages[0]?.meta.last_id ?? 0, true);
  const showNew = useFeedFromTop();

  return (
    <Page title="For you" extra={<HomeMenu />}>
      <FeedLinks />
      <ComposerRow />
      {newPosts > 0 && (
        // It waits for a tap, because new posts would move what someone is reading.
        <div className="new-posts">
          <button type="button" className="button" onClick={showNew}>
            Show {newPosts >= 100 ? '100 or more' : newPosts} new {newPosts === 1 ? 'post' : 'posts'}
          </button>
        </div>
      )}
      <PostList
        seenIn="for_you"
        name="for-you"
        query={feed}
        empty={
          <Empty
            icon={<Users size={26} />}
            title="Your feed starts with people"
            text="Follow a few students or join a community. Until then you see posts from your faculty."
          >
            <Link href="/explore" className="button is-solid">
              Find people
            </Link>
            <Link href="/communities" className="button">
              Browse communities
            </Link>
          </Empty>
        }
        end="That is everything for now."
      />
    </Page>
  );
}
