'use client';

import Link from 'next/link';
import { createContext, useContext, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { ChevronRight, Plus } from '@/components/ui/icons';
import { Avatar } from '@/components/shared/Avatar';
import { FacultyTag } from '@/components/shared/FacultyTag';
import { renderRichContent } from '@/components/thread/MentionText';
import { useFollowUser } from '@/hooks/useFollowUser';
import { openedProfileFrom } from '@/lib/openedFrom';
import type { FeedAuthor, FeedCommunity } from '@/lib/services/threads';
import { cn } from '@/lib/utils';

/** What the reader searched for. Posts inside show it in bold. */
export const FoundWords = createContext('');

interface PostPhotoProps {
  author: FeedAuthor;
  size?: number;
  /** The post the photo sits on. */
  post?: number;
  /** Shows a small plus that follows the author. */
  canFollow?: boolean;
}

export function PostPhoto({ author, size = 36, post, canFollow }: PostPhotoProps) {
  const { follow } = useFollowUser(author.id, post);
  return (
    <span className="post-photo">
      {/* The name beside it is the same link, so the keyboard and the screen reader skip this one. */}
      <Link
        href={`/profile/${author.id}`}
        prefetch={false}
        tabIndex={-1}
        aria-hidden="true"
        onClick={() => post && openedProfileFrom(author.id, post)}
      >
        <Avatar username={author.username} avatarUrl={author.avatar_url} size={size} />
      </Link>
      {canFollow && (
        <button type="button" aria-label={`Follow ${author.username}`} onClick={() => follow.mutate()}>
          <Plus size={12} strokeWidth={3} />
        </button>
      )}
    </span>
  );
}

interface PostHeadProps {
  id: number;
  author: FeedAuthor;
  community?: FeedCommunity;
  time: string;
  /** The exact time, for people who hover over the short one. */
  exactTime?: string;
  children?: ReactNode;
}

export function PostHead({ id, author, community, time, exactTime, children }: PostHeadProps) {
  return (
    <header className="post-head">
      <Link href={`/profile/${author.id}`} prefetch={false} className="post-name link" onClick={() => openedProfileFrom(author.id, id)}>
        {author.username}
      </Link>
      <FacultyTag name={author.faculty?.faculty_name} />
      {community && (
        <Link href={`/communities/${community.id}`} prefetch={false} className="post-community link">
          <ChevronRight size={13} aria-label="in" />
          <span className="truncate">{community.name}</span>
        </Link>
      )}
      <Link href={`/thread/${id}`} prefetch={false} className="post-time link" title={exactTime}>
        {time}
      </Link>
      {children}
    </header>
  );
}

/** Six lines, then "Read all". The post page shows everything. */
export function PostText({ text, full }: { text: string; full?: boolean }) {
  const ref = useRef<HTMLDivElement>(null);
  const [isCut, setIsCut] = useState(false);
  const [open, setOpen] = useState(false);
  const found = useContext(FoundWords);
  const mayBeLong = !full && (text.length > 180 || text.split('\n').length > 6);

  useLayoutEffect(() => {
    const box = ref.current;
    if (mayBeLong && box) setIsCut(box.scrollHeight > box.clientHeight + 1);
  }, [mayBeLong, text]);

  if (!text.trim()) return null;
  return (
    <>
      <div ref={ref} className={cn('post-text', mayBeLong && !open && 'is-cut')}>
        {renderRichContent(text, found)}
      </div>
      {isCut && !open && (
        <button type="button" className="post-more link" onClick={() => setOpen(true)}>
          Read all
        </button>
      )}
    </>
  );
}
