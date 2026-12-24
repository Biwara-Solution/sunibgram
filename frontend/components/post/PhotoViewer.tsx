'use client';

import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { PanelClose, PanelOpen } from '@/components/ui/icons';
import { DialogShell } from '@/components/ui/Modal';
import { PhotoStage } from '@/components/ui/PhotoStage';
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
          <PostPhoto author={post.author} post={postIdOf(post)} />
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
  const [panel, setPanel] = useState(true);
  const photos = post.media.map((m, i) => ({
    url: m.url,
    alt: `Photo ${i + 1} of ${post.media.length} by ${post.author.username}`,
    width: m.width,
    height: m.height,
  }));

  return (
    <DialogShell label={`Photo by ${post.author.username}`} className="viewer" onClose={onClose}>
      <PhotoStage photos={photos} start={start} onClose={onClose}>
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
        <PostActions
          post={post}
          onReply={() => {
            // Closing goes one step back first.
            window.addEventListener('popstate', () => router.push(`/thread/${postIdOf(post)}#reply`), { once: true });
            onClose();
          }}
        />
      </PhotoStage>
      {wide && panel && <Panel post={post} />}
    </DialogShell>
  );
}
