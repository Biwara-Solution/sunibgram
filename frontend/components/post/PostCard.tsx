'use client';

import dynamic from 'next/dynamic';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { memo, useEffect, useRef, useState, type MouseEvent } from 'react';
import { Calendar, Clock, Pin, Repeat2 } from '@/components/ui/icons';
import { useFoldPost } from '@/hooks/usePostModeration';
import type { CommunityVisibility } from '@/lib/services/communities';
import type { ThreadItem } from '@/lib/services/threads';
import { postIdOf } from '@/lib/threadCache';
import { shortTimeAgo, timeAgo, timeLeft } from '@/lib/utils';
import { useAuthStore } from '@/stores/authStore';
import { PostActions } from './PostActions';
import { PostMedia } from './PostMedia';
import { PostMenu } from './PostMenu';
import { PostHead, PostPhoto, PostText } from './PostParts';
import { PostPoll } from './PostPoll';
import { QuotedPost } from './QuotedPost';

// Few readers open these, so the feed does not wait for their code.
const PhotoViewer = dynamic(() => import('./PhotoViewer').then((m) => m.PhotoViewer), { ssr: false });
const EditPost = dynamic(() => import('@/components/compose/EditPost').then((m) => m.EditPost), { ssr: false });

export interface PostCardProps {
  post: ThreadItem;
  /** The post that its own page is about: all of the text, and it does not open on click. */
  main?: boolean;
  /** A line to the next post in the same conversation. */
  line?: boolean;
  hideParent?: boolean;
  /** The list belongs to this post's community, so its name is not repeated. */
  inCommunity?: boolean;
  /** Set when the reader is an admin of the post's community. Says what kind it is. */
  communityAdmin?: CommunityVisibility;
  /** The list is on a profile, where one post can be pinned. */
  onProfile?: boolean;
  /** The list belongs to this post's event, so its name is not repeated. */
  inEvent?: boolean;
  /** The reader organises that event. */
  eventOrganiser?: boolean;
  /** Why the post is in the list. */
  note?: string;
  /** On the first screen: its photo loads at once. */
  first?: boolean;
  onReply?: () => void;
  onDeleted?: () => void;
}

function Card({
  post, main, line, hideParent, inCommunity, communityAdmin, onProfile, inEvent, eventOrganiser, note, first, onReply, onDeleted,
}: PostCardProps) {
  const router = useRouter();
  const myId = useAuthStore((s) => s.user?.id);
  const fold = useFoldPost(post);
  const [editing, setEditing] = useState(false);
  const [foldedHere, setFoldedHere] = useState(false);
  const [photo, setPhoto] = useState<number>();
  const card = useRef<HTMLElement>(null);
  const away = editing || (foldedHere && !!post.folded);
  const wasAway = useRef(false);
  // The button that brought the post back is gone, so the keyboard goes on at the menu of the post.
  useEffect(() => {
    if (wasAway.current && !away && document.activeElement === document.body) {
      card.current?.querySelector<HTMLElement>('[aria-label="More options for this post"]')?.focus({ preventScroll: true });
    }
    wasAway.current = away;
  }, [away]);
  const id = postIdOf(post);
  const { author } = post;
  const parent = hideParent ? undefined : post.parent_context;
  const canFollow = author.id !== myId && post.is_following === false;

  if (post.folded) {
    const text = {
      hide: 'Hidden. You will see fewer posts like this one in For you.',
      mute: `Muted ${author.username}. You no longer see their posts.`,
      block: `Blocked ${author.username}. You no longer see each other.`,
    }[post.folded];
    return (
      <div className="post-folded">
        <p>{text}</p>
        <button
          type="button"
          className="button is-small"
          // The menu that had the focus is gone.
          autoFocus={foldedHere}
          onClick={() => fold.mutate({ kind: post.folded!, undo: true })}
        >
          Undo
        </button>
      </div>
    );
  }

  const openPost = (e: MouseEvent) => {
    const inControl = (e.target as HTMLElement).closest('a, button, video, input, textarea, label, dialog, [role=menu]');
    if (main || editing || inControl || window.getSelection()?.toString()) return;
    router.push(`/thread/${id}`);
  };

  const photoAndName = {
    photo: <PostPhoto author={author} post={id} canFollow={canFollow} />,
    head: (
      <PostHead
        id={id}
        author={author}
        community={inCommunity ? undefined : post.community}
        time={shortTimeAgo(post.time_ago)}
        exactTime={post.created_at}
      >
        <PostMenu
          post={post}
          communityAdmin={communityAdmin}
          eventOrganiser={eventOrganiser}
          onEdit={() => setEditing(true)}
          onFold={(kind) => {
            setFoldedHere(true);
            fold.mutate({ kind });
          }}
          onDeleted={onDeleted}
        />
      </PostHead>
    ),
  };

  const body = editing ? (
    <EditPost post={post} onClose={() => setEditing(false)} />
  ) : (
    <>
      <PostText text={post.content} full={main} />
      {post.poll ? (
        <PostPoll post={post} />
      ) : (
        <PostMedia media={post.media} author={author.username} first={first} onOpen={setPhoto} />
      )}
      {post.quote && <QuotedPost {...post.quote} />}
      {!inEvent && post.event_id && post.event_name && (
        <Link href={`/events/${post.event_id}`} prefetch={false} className="post-event">
          <Calendar size={20} />
          <span className="truncate">{post.event_name}</span>
        </Link>
      )}
      {post.ends_at && (
        <p className="day-note">
          {author.id === myId ? 'Only you see who liked it and the numbers.' : `Replies go to ${author.username} as a message.`}
        </p>
      )}
      <PostActions post={post} onReply={onReply} />
    </>
  );

  return (
    // The time in the head is the real link. A click on empty space is a shortcut for it.
    <article ref={card} className={`post${main ? ' is-main' : ''}`} data-line={line || undefined} onClick={openPost}>
      {post.reposted_by_username && (
        <p className="post-note">
          <Repeat2 size={15} />
          <Link href={`/profile/${post.reposted_by_id}`} prefetch={false} className="link">
            Reposted by {post.reposted_by_id === myId ? 'you' : post.reposted_by_username}
          </Link>
        </p>
      )}
      {note && <p className="post-note">{note}</p>}
      {((onProfile && post.is_pin) || (inCommunity && post.pinned_by_admin) || (inEvent && post.pinned_by_event_admin)) && (
        <p className="post-note">
          <Pin size={15} /> Pinned
        </p>
      )}
      {post.ends_at && (
        <p className="post-note">
          <Clock size={15} /> {timeLeft(post.ends_at)}
        </p>
      )}
      {parent && (
        <div className="post-row" data-line>
          <PostPhoto author={parent.author} post={parent.id} />
          <div className="post-parent">
            <PostHead id={parent.id} author={parent.author} time={shortTimeAgo(timeAgo(parent.created_at))} exactTime={parent.created_at} />
            <PostText text={parent.content} />
            <PostMedia media={parent.media} author={parent.author.username} />
            {parent.quote && <QuotedPost {...parent.quote} />}
          </div>
        </div>
      )}
      <div className="post-row" data-line={line || undefined}>
        {photoAndName.photo}
        <div>
          {photoAndName.head}
          {!main && body}
        </div>
      </div>
      {main && body}
      {photo !== undefined && <PhotoViewer post={post} start={photo} onClose={() => setPhoto(undefined)} />}
    </article>
  );
}

/** A like changes one post, so only that one draws again. */
export const PostCard = memo(Card);
