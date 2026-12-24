'use client';

import { PostList } from '@/components/feed/PostList';
import { Page } from '@/components/layout/Page';
import { Heart } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useMyLikes } from '@/hooks/useMyLikes';

export default function LikedPage() {
  return (
    <Page title="Liked" back="/">
      <p className="feed-intro">Only you can see this list.</p>
      <PostList
        name="liked"
        query={useMyLikes()}
        empty={<Empty icon={<Heart size={26} />} title="No likes yet" text="Posts you like collect here, newest first." />}
      />
    </Page>
  );
}
