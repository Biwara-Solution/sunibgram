'use client';

import dynamic from 'next/dynamic';
import { usePathname, useRouter } from 'next/navigation';
import { useRef, useState } from 'react';
import { toast } from 'sonner';
import { Bookmark, Heart, MessageCircle, Quote, Repeat2, Share2 } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { useThreadActions } from '@/hooks/useThreadActions';
import type { ThreadItem } from '@/lib/services/threads';
import { postIdOf } from '@/lib/threadCache';
import { shortCount } from '@/lib/utils';
import { useAuthStore } from '@/stores/authStore';
import { useComposeStore } from '@/stores/composeStore';

// Windows that open later. The feed does not wait for their code.
const ShareModal = dynamic(() => import('@/components/share/ShareModal').then((m) => m.ShareModal), { ssr: false });
const MessageReply = dynamic(() => import('./MessageReply').then((m) => m.MessageReply), { ssr: false });
const SaveToCollection = dynamic(() => import('./SaveToCollection').then((m) => m.SaveToCollection), { ssr: false });

function Count({ n }: { n: number }) {
  return n > 0 && <span>{shortCount(n)}</span>;
}

interface PostActionsProps {
  post: ThreadItem;
  /** Without it, Reply opens the window for a reply. */
  onReply?: () => void;
}

export function PostActions({ post, onReply }: PostActionsProps) {
  const act = useThreadActions(post);
  const mine = useAuthStore((s) => s.user?.id) === post.author.id;
  const router = useRouter();
  const pathname = usePathname();
  const openReply = useComposeStore((s) => s.openReply);
  const openQuote = useComposeStore((s) => s.openQuote);
  const [opened, setOpened] = useState<'share' | 'collections' | 'message'>();
  const held = useRef<ReturnType<typeof setTimeout>>(undefined);
  const heldLong = useRef(false);
  const id = postIdOf(post);
  const { stats } = post;
  const close = () => setOpened(undefined);

  // Nobody but its author sees the numbers of a 24-hour post, and replies are private.
  const isDay = !!post.ends_at;
  if (isDay && !mine) {
    return (
      <div className="post-actions">
        <button
          type="button"
          aria-label="Like"
          aria-pressed={!!post.is_liked}
          className={post.is_liked ? 'is-liked' : undefined}
          onClick={() => act('like')}
        >
          <Heart fill={post.is_liked ? 'currentColor' : 'none'} />
        </button>
        <button type="button" aria-label="Reply in a message" onClick={() => setOpened('message')}>
          <MessageCircle />
        </button>
        {opened === 'message' && <MessageReply post={post} onClose={close} />}
      </div>
    );
  }

  // The page of the post says who can reply.
  const reply = () => {
    if (post.cannot_reply && pathname === `/thread/${id}`) toast('You cannot reply to this post');
    else if (onReply) onReply();
    else if (post.cannot_reply) router.push(`/thread/${id}`);
    else openReply(post);
  };

  const save = () => {
    // A long press already opened the collections.
    if (heldLong.current) {
      heldLong.current = false;
      return;
    }
    act('save');
    if (post.is_bookmarked) toast('Removed from Saved');
    else toast('Saved', { action: { label: 'Add to a collection', onClick: () => setOpened('collections') } });
  };

  return (
    <div className="post-actions">
      <button
        type="button"
        aria-label={`Like, ${stats.likes}`}
        aria-pressed={!!post.is_liked}
        className={post.is_liked ? 'is-liked' : undefined}
        onClick={() => act('like')}
      >
        <Heart fill={post.is_liked ? 'currentColor' : 'none'} />
        <Count n={stats.likes} />
      </button>
      <button
        type="button"
        aria-label={isDay ? `Replies in your messages, ${stats.comments}` : `Reply, ${stats.comments}`}
        onClick={isDay ? () => router.push('/messages') : reply}
      >
        <MessageCircle />
        <Count n={stats.comments} />
      </button>
      <Menu
        label="Repost or quote"
        width={200}
        align="start"
        trigger={(props) => (
          <button {...props} aria-label={`Repost or quote, ${stats.reposts}`} className={post.is_reposted ? 'is-on' : undefined}>
            <Repeat2 {...(post.is_reposted && { strokeWidth: 2.6 })} />
            <Count n={stats.reposts} />
          </button>
        )}
      >
        <MenuItem icon={<Repeat2 size={19} />} onSelect={() => act('repost')}>
          {post.is_reposted ? 'Remove repost' : 'Repost'}
        </MenuItem>
        <MenuItem icon={<Quote size={19} />} onSelect={() => openQuote(post)}>
          Quote
        </MenuItem>
      </Menu>
      <button type="button" aria-label={`Share, ${stats.shares}`} onClick={() => setOpened('share')}>
        <Share2 />
        <Count n={stats.shares} />
      </button>
      <button
        type="button"
        aria-label="Save"
        aria-pressed={!!post.is_bookmarked}
        className={post.is_bookmarked ? 'is-on' : undefined}
        title="Hold to choose a collection"
        onClick={save}
        onContextMenu={(e) => {
          e.preventDefault();
          clearTimeout(held.current);
          setOpened('collections');
        }}
        onPointerDown={(e) => {
          heldLong.current = false;
          if (e.button !== 0) return;
          held.current = setTimeout(() => {
            heldLong.current = true;
            setOpened('collections');
          }, 500);
        }}
        onPointerUp={() => clearTimeout(held.current)}
        onPointerLeave={() => clearTimeout(held.current)}
        onPointerCancel={() => clearTimeout(held.current)}
      >
        <Bookmark fill={post.is_bookmarked ? 'currentColor' : 'none'} />
      </button>
      {opened === 'share' && <ShareModal postId={id} onClose={close} />}
      {opened === 'collections' && <SaveToCollection postId={id} onClose={close} />}
    </div>
  );
}
