'use client';

import dynamic from 'next/dynamic';
import Link from 'next/link';
import { useParams, useRouter } from 'next/navigation';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { MentionFieldHandle } from '@/components/compose/MentionField';
import { ReplyBox } from '@/components/compose/ReplyBox';
import { PostList } from '@/components/feed/PostList';
import { Page } from '@/components/layout/Page';
import { PostCard } from '@/components/post/PostCard';
import { PostHidden } from '@/components/post/PostHidden';
import { PostSkeleton, PostSkeletons } from '@/components/post/PostSkeleton';
import { AlertTriangle, Check, ChevronDown, ChevronRight, Lock } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { useCommunity } from '@/hooks/useCommunities';
import { useThreadChain } from '@/hooks/useThread';
import { cameBack } from '@/lib/cameBack';
import { watchPost } from '@/lib/seenPosts';
import type { ReplySort, ThreadItem } from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';

const PostActivity = dynamic(() => import('@/components/post/PostActivity').then((m) => m.PostActivity), { ssr: false });

const SORTS: { value: ReplySort; label: string }[] = [
  { value: 'top', label: 'Top' },
  { value: 'recent', label: 'Recent' },
];

export default function PostPage() {
  const { id } = useParams<{ id: string }>();
  // The key starts every post fresh: its own place, sort and reply text.
  return (
    <Page title="Post" back="/">
      <OpenPost key={id} id={Number(id)} />
    </Page>
  );
}

function OpenPost({ id }: { id: number }) {
  const router = useRouter();
  const myId = useAuthStore((s) => s.user?.id);
  const [sort, setSort] = useState<ReplySort>('top');
  const [showActivity, setShowActivity] = useState(false);
  const { post, ancestors, chain, replies, query, originalId, hidden, isGone, failed, retry } = useThreadChain(id, sort);
  const { data: community } = useCommunity(post?.community?.id);
  const communityAdmin = community?.role === 'ADMIN' ? community.visibility : undefined;
  const main = useRef<HTMLDivElement>(null);
  const field = useRef<MentionFieldHandle>(null);

  useEffect(() => {
    if (originalId && originalId !== id) router.replace(`/thread/${originalId}`);
  }, [originalId, id, router]);

  // What this post answers appears above it without moving the post on the screen.
  const above = ancestors.length;
  useLayoutEffect(() => {
    if (above === 0 || cameBack()) return;
    const toPost = () => main.current?.scrollIntoView({ block: 'start' });
    toPost();
    // Next.js moves a new page to its top after this.
    const frame = requestAnimationFrame(toPost);
    return () => cancelAnimationFrame(frame);
  }, [above]);

  const isOpen = !!post;
  useEffect(() => {
    if (isOpen && window.location.hash === '#reply') field.current?.focus();
  }, [isOpen]);
  useEffect(() => (isOpen && main.current ? watchPost(main.current, 'other') : undefined), [isOpen]);

  if (isGone) {
    return (
      <Empty title="This post is gone" text="It was deleted or hidden by its author, or the link is wrong.">
        <Link href="/" className="button is-solid">
          Back to Home
        </Link>
      </Empty>
    );
  }
  if (hidden) return <PostHidden hidden={hidden} />;
  if (failed) {
    return (
      <Empty title="Couldn't load the post" icon={<AlertTriangle size={26} />}>
        <button type="button" className="button is-solid" onClick={retry}>
          Try again
        </button>
      </Empty>
    );
  }
  if (!post) {
    return (
      <>
        <PostSkeleton photo />
        <PostSkeletons />
      </>
    );
  }

  // Replies to a 24-hour post are messages.
  const isDay = !!post.ends_at;
  const writeReply = () => field.current?.focus();
  // The author of the first post in the conversation decides who can reply.
  const host = (ancestors[0] ?? post).author.username;

  return (
    <div className="open-post">
      {ancestors.map((item) => (
        <PostCard key={item.id} post={item} line hideParent communityAdmin={communityAdmin} />
      ))}
      <div ref={main} data-post-id={id} className="open-post-rest">
        <PostCard
          post={post}
          main
          first
          hideParent
          communityAdmin={communityAdmin}
          onReply={writeReply}
          onDeleted={() => router.replace('/')}
        />
        {isDay ? null : post.cannot_reply ? (
          <p className="cannot-reply">
            <Lock size={18} /> {whoCanReply(post, host)}
          </p>
        ) : (
          <ReplyBox ref={field} post={post} />
        )}
        {(!isDay || post.author.id === myId) && (
          <div className="reply-sort">
            {!isDay && (
              <Menu
                label="Order of replies"
                align="start"
                width={180}
                trigger={(props) => (
                  <button {...props} className="button is-plain">
                    {SORTS.find((s) => s.value === sort)?.label}
                    <ChevronDown size={17} />
                  </button>
                )}
              >
                {SORTS.map(({ value, label }) => (
                  <MenuItem
                    key={value}
                    checked={sort === value}
                    icon={sort === value && <Check size={18} />}
                    onSelect={() => setSort(value)}
                  >
                    {label}
                  </MenuItem>
                ))}
              </Menu>
            )}
            <button type="button" className="button is-plain" style={{ marginLeft: 'auto' }} onClick={() => setShowActivity(true)}>
              View activity
              <ChevronRight size={16} />
            </button>
          </div>
        )}
        {showActivity && <PostActivity post={post} onClose={() => setShowActivity(false)} />}
        {chain.length > 0 && (
          <div className="post-chain">
            {chain.map((item, i) => (
              <PostCard key={item.id} post={item} hideParent communityAdmin={communityAdmin} line={i < chain.length - 1} />
            ))}
          </div>
        )}
        <PostList
          query={query}
          posts={replies}
          name={`thread-${id}-${sort}`}
          seenIn="other"
          card={{ hideParent: true, communityAdmin }}
          empty={
            chain.length > 0 || post.cannot_reply || isDay ? null : (
              <Empty title="No replies yet" text={`Be the first to answer ${post.author.username}.`}>
                <button type="button" className="button is-solid" onClick={writeReply}>
                  Write a reply
                </button>
              </Empty>
            )
          }
        />
      </div>
    </div>
  );
}

function whoCanReply({ reply_permission }: ThreadItem, host: string): string {
  return reply_permission === 'MUTUAL'
    ? `Only people ${host} follows, and who follow back, can reply.`
    : `Only people ${host} follows can reply.`;
}
