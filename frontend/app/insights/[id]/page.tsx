'use client';

import Link from 'next/link';
import { useParams, useRouter } from 'next/navigation';
import { InsightsFailed, InsightsLoading, NumberList, NumberRow, since } from '@/components/insights/parts';
import { Page } from '@/components/layout/Page';
import { PostCard } from '@/components/post/PostCard';
import { PostSkeleton } from '@/components/post/PostSkeleton';
import { Lock } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { usePostInsights } from '@/hooks/useInsights';

export default function PostInsightsPage() {
  const id = Number(useParams<{ id: string }>().id);
  return (
    <Page title="Insights" back="/insights">
      <PostNumbers key={id} id={id} />
    </Page>
  );
}

function PostNumbers({ id }: { id: number }) {
  const router = useRouter();
  const { post, numbers, isGone, isForbidden, failed, retry } = usePostInsights(id);

  if (isGone) {
    return (
      <Empty title="This post is gone" text="It was deleted, or the link is wrong.">
        <Link href="/insights" className="button">
          See all insights
        </Link>
      </Empty>
    );
  }
  if (isForbidden) {
    return (
      <Empty icon={<Lock size={26} />} title="Only the owner can see this">
        <Link href={post ? `/profile/${post.author.id}` : '/profile'} className="button">
          Back to profile
        </Link>
      </Empty>
    );
  }
  if (failed) return <InsightsFailed onRetry={retry} />;
  if (!post || !numbers) {
    return (
      <>
        <PostSkeleton />
        <InsightsLoading />
      </>
    );
  }
  return (
    <>
      <PostCard post={post} first hideParent onDeleted={() => router.replace('/insights')} />
      <NumberList>
        <NumberRow label="Views" text={numbers.counted_since ? since(numbers.counted_since) : undefined} value={numbers.views} />
        <NumberRow label="Replies" value={post.stats.comments} />
        <NumberRow label="Profile visits" text="People who opened your profile from it" value={numbers.profile_visits} />
        <NumberRow label="Follows" text="People who followed you from it" value={numbers.follows} />
      </NumberList>
    </>
  );
}
