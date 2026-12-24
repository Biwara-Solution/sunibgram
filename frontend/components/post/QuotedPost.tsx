'use client';

import { useRouter } from 'next/navigation';
import type { MouseEvent } from 'react';
import type { FeedParentContext, FeedQuote } from '@/lib/services/threads';
import { shortTimeAgo, timeAgo } from '@/lib/utils';
import { PostMedia } from './PostMedia';
import { PostHead, PostPhoto, PostText } from './PostParts';

type Shown = Pick<FeedParentContext, 'author' | 'content' | 'media' | 'poll' | 'created_at'>;

interface QuotedPostProps extends Pick<FeedQuote, 'id' | 'deleted'> {
  post?: Shown;
  /** While writing, a click must not leave the window. */
  still?: boolean;
}

/** The post that a quote shows under its own words. */
export function QuotedPost({ id, deleted, post, still }: QuotedPostProps) {
  const router = useRouter();
  if (!post) return <p className="post-quote">{deleted ? 'This post was deleted by its author.' : 'This post is not available.'}</p>;

  const go = still ? undefined : () => router.push(`/thread/${id}`);
  // The time is the real link. A click on empty space is a shortcut for it, as in the post around it.
  const open = (e: MouseEvent) => {
    e.stopPropagation();
    if ((e.target as HTMLElement).closest('a, button, video') || window.getSelection()?.toString()) return;
    go?.();
  };

  return (
    <div className="post-quote" data-still={still || undefined} onClick={open}>
      <div className="post-quote-head">
        <PostPhoto author={post.author} post={id} size={22} />
        <PostHead id={id} author={post.author} time={shortTimeAgo(timeAgo(post.created_at))} exactTime={post.created_at} />
      </div>
      <PostText text={post.content} />
      {post.poll ? <p style={{ color: 'var(--sec)' }}>Poll</p> : <PostMedia media={post.media} author={post.author.username} onOpen={go} />}
    </div>
  );
}
