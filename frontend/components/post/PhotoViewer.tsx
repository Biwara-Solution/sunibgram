'use client';

import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { ChevronLeft, ChevronRight, PanelClose, PanelOpen, X } from '@/components/ui/icons';
import { DialogShell } from '@/components/ui/Modal';
import { useMediaQuery } from '@/hooks/useMediaQuery';
import { useThreadChain } from '@/hooks/useThread';
import type { ThreadItem } from '@/lib/services/threads';
import { postIdOf } from '@/lib/threadCache';
import { shortTimeAgo } from '@/lib/utils';
import { PostActions } from './PostActions';
import { PostCard } from './PostCard';
import { PostHead, PostPhoto, PostText } from './PostParts';

function Panel({ post }: { post: ThreadItem }) {
  const { replies, chain, query, failed } = useThreadChain(postIdOf(post));
  const all = [...chain, ...replies];
  return (
    <aside className="viewer-panel" aria-label="Post and replies">
      <div className="post" style={{ borderBottom: '1px solid var(--line)' }}>
        <div className="post-row">
          <PostPhoto author={post.author} />
          <div>
            <PostHead id={postIdOf(post)} author={post.author} time={shortTimeAgo(post.time_ago)} exactTime={post.created_at} />
            <PostText text={post.content} full />
          </div>
        </div>
      </div>
      {query.isLoading && <span className="bone" style={{ height: 96, margin: 20 }} />}
      {failed && <p className="viewer-note">Couldn&apos;t load the replies.</p>}
      {query.data && all.length === 0 && <p className="viewer-note">No replies yet</p>}
      {all.map((reply) => (
        <PostCard key={reply.id} post={reply} hideParent />
      ))}
    </aside>
  );
}

export function PhotoViewer({ post, start, onClose }: { post: ThreadItem; start: number; onClose: () => void }) {
  const router = useRouter();
  const wide = useMediaQuery('(min-width: 1000px)');
  const [at, setAt] = useState(start);
  const [panel, setPanel] = useState(true);
  const count = post.media.length;
  const item = post.media[at];
  const go = (step: number) => setAt((i) => Math.min(count - 1, Math.max(0, i + step)));

  return (
    <DialogShell label={`Photo by ${post.author.username}`} className="viewer" onClose={onClose}>
      <div
        className="viewer-stage"
        onKeyDown={(e) => {
          if (e.key === 'ArrowLeft') go(-1);
          if (e.key === 'ArrowRight') go(1);
        }}
      >
        <button type="button" className="icon-button viewer-close" aria-label="Close" onClick={onClose}>
          <X size={24} />
        </button>
        {wide && (
          <button
            type="button"
            className="icon-button viewer-toggle"
            aria-label={panel ? 'Hide replies' : 'Show replies'}
            onClick={() => setPanel(!panel)}
          >
            {panel ? <PanelClose size={22} /> : <PanelOpen size={22} />}
          </button>
        )}
        {/* eslint-disable-next-line @next/next/no-img-element */}
        <img
          key={item.media_id}
          src={item.url}
          alt={`Photo ${at + 1} of ${count} by ${post.author.username}`}
          width={item.width || undefined}
          height={item.height || undefined}
        />
        {at > 0 && (
          <button type="button" className="icon-button viewer-prev" aria-label="Previous photo" onClick={() => go(-1)}>
            <ChevronLeft size={24} />
          </button>
        )}
        {at < count - 1 && (
          <button type="button" className="icon-button viewer-next" aria-label="Next photo" onClick={() => go(1)}>
            <ChevronRight size={24} />
          </button>
        )}
        <PostActions
          post={post}
          onReply={() => {
            onClose();
            router.push(`/thread/${postIdOf(post)}#reply`);
          }}
        />
      </div>
      {wide && panel && <Panel post={post} />}
    </DialogShell>
  );
}
