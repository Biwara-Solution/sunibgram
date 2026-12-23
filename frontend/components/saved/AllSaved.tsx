'use client';

import Link from 'next/link';
import { PostList } from '@/components/feed/PostList';
import { Page } from '@/components/layout/Page';
import { Empty } from '@/components/ui/Empty';
import { Bookmark } from '@/components/ui/icons';
import { useSavedPosts } from '@/hooks/useCollections';

export function AllSaved() {
  return (
    <Page title="All saved posts" back="/bookmarks">
      <PostList
        name="saved"
        query={useSavedPosts()}
        empty={
          <Empty icon={<Bookmark size={26} />} title="Nothing saved yet" text="Tap the bookmark under a post to keep it here.">
            <Link href="/" className="button">
              Go to Home
            </Link>
          </Empty>
        }
      />
    </Page>
  );
}
