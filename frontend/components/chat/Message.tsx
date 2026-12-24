'use client';

import Link from 'next/link';
import { memo, useRef, useState, type ReactNode } from 'react';
import { toast } from 'sonner';
import { renderRichContent } from '@/components/thread/MentionText';
import { Copy, Heart, MoreHorizontal, Pencil, Reply, Trash2 } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { DialogShell } from '@/components/ui/Modal';
import { PhotoStage } from '@/components/ui/PhotoStage';
import { clock } from '@/lib/chatText';
import { decodeMentionsForEditing } from '@/lib/mentions';
import type { ChatMessage, ChatReplyInfo, SharedThreadEmbed } from '@/lib/services/chat';
import { nameOf, parseTime } from '@/lib/utils';
import { useAuthStore } from '@/stores/authStore';
import { VoiceNote } from './VoiceNote';

export type MessageAction = 'reply' | 'react' | 'edit' | 'delete';

export const quoteText = ({ deleted, message, gif_url }: ChatReplyInfo) =>
  deleted ? 'Message deleted' : message || (gif_url ? 'GIF' : 'Photo, video or voice note');

function SharedPost({ post }: { post: SharedThreadEmbed }) {
  const myId = useAuthStore((s) => s.user?.id);
  if (post.deleted || !post.author) return <p className="is-gone">This post is not available.</p>;
  const { user_id: authorId, username } = post.author;
  return (
    <Link href={`/thread/${post.thread_id}`} className="shared-post">
      <b className="truncate">{!post.is_day_post ? username : authorId === myId ? 'Your 24-hour post' : `${username}, 24-hour post`}</b>
      <span>{decodeMentionsForEditing(post.content).text || 'Photo or video'}</span>
      {post.community_name && <small className="truncate">in {post.community_name}</small>}
    </Link>
  );
}

function Photos({ images, sender }: { images: { url: string; small_url?: string }[]; sender: string }) {
  const [opened, setOpened] = useState<number>();
  const photos = images.map(({ url, small_url }, i) => ({ url, small: small_url || url, alt: `Photo ${i + 1} of ${images.length} from ${sender}` }));
  return (
    <div className={`message-photos${images.length > 1 ? ' is-many' : ''}`}>
      {photos.map(({ url, small, alt }, i) => (
        <button key={url} type="button" onClick={() => setOpened(i)}>
          {/* eslint-disable-next-line @next/next/no-img-element */}
          <img src={small} alt={alt} width={240} height={160} loading="lazy" />
        </button>
      ))}
      {opened !== undefined && (
        <DialogShell label={`Photo from ${sender}`} className="viewer" onClose={() => setOpened(undefined)}>
          <PhotoStage photos={photos} start={opened} onClose={() => setOpened(undefined)} />
        </DialogShell>
      )}
    </div>
  );
}

function whoReacted(ids: number[], myId: number, names: Map<number, string>): string {
  const others = ids.filter((id) => id !== myId).map((id) => names.get(id) ?? 'Someone who left');
  const [first, ...rest] = ids.includes(myId) ? ['You', ...others] : others;
  if (rest.length === 0) return first;
  return rest.length === 1 ? `${first} and ${rest[0]}` : `${first} and ${rest.length} others`;
}

interface MessageProps {
  message: ChatMessage;
  mine: boolean;
  /** The first of several from the same person. */
  first: boolean;
  /** Shows who wrote it, in a group. */
  named: boolean;
  /** The message that this one answers is on screen. */
  canJump: boolean;
  /** Nobody can write here, for example after a block. */
  closed: boolean;
  myId: number;
  names: Map<number, string>;
  /** Whether it was edited and read. */
  status?: string;
  /** Under a message that is on its way. */
  children?: ReactNode;
  onAction: (action: MessageAction, message: ChatMessage) => void;
  onReact: (message: ChatMessage, emoji: string) => void;
}

/** One message with its menu. On a phone the menu opens when the message is held. */
export const Message = memo(function Message({
  message, mine, first, named, canJump, closed, myId, names, status, children, onAction, onReact,
}: MessageProps) {
  const row = useRef<HTMLDivElement>(null);
  const hold = useRef<ReturnType<typeof setTimeout>>(undefined);
  const { chat_id: id, sender, message: text, reply_to: quote, gif_url: gif, shared_thread: post, media } = message;
  const deleted = !!message.deleted_at;
  const waiting = id < 0;
  const images: { url: string; small_url?: string }[] = media.filter((m) => m.media_type.startsWith('image/'));
  if (gif) images.push({ url: gif });
  const time = clock(parseTime(message.created_at));

  const jump = () => {
    const target = document.getElementById(`message-${quote!.chat_id}`);
    target?.scrollIntoView({ block: 'center' });
    target?.animate([{ background: 'var(--hover)' }, { background: 'transparent' }], 1600);
  };
  const letGo = () => clearTimeout(hold.current);

  const quoteLine = quote && `${nameOf(quote.sender.username)}: ${quoteText(quote)}`;
  const files = media.filter((m) => !m.media_type.startsWith('image/'));
  const hasBubble = deleted || !!quote || !!text || !!post || files.some((m) => m.media_type.startsWith('audio/'));

  return (
    <div
      ref={row}
      id={`message-${id}`}
      className={`message${mine ? ' is-mine' : ''}${first ? ' is-first' : ''}`}
      title={time}
    >
      {named && <p className="message-name">{nameOf(sender.username)}</p>}
      <div className="message-row">
        <div
          className="message-body"
          onPointerDown={(e) => {
            letGo();
            if (e.pointerType !== 'touch') return;
            hold.current = setTimeout(
              () => row.current?.querySelector<HTMLButtonElement>('[aria-haspopup=menu]')?.click(),
              450,
            );
          }}
          onPointerUp={letGo}
          onPointerCancel={letGo}
          onPointerMove={letGo}
        >
          {images.length > 0 && <Photos images={images} sender={nameOf(sender.username)} />}
          {files
            .filter((m) => m.media_type.startsWith('video/'))
            .map((m) => (
              <video key={m.media_id} src={m.url} controls playsInline preload="metadata" width={240} height={160} />
            ))}
          {hasBubble && (
            <div className="bubble">
              {quoteLine &&
                (canJump ? (
                  <button type="button" className="bubble-quote truncate" onClick={jump}>
                    {quoteLine}
                  </button>
                ) : (
                  <p className="bubble-quote truncate">{quoteLine}</p>
                ))}
              {files
                .filter((m) => m.media_type.startsWith('audio/'))
                .map((m) => (
                  <VoiceNote key={m.media_id} url={m.url} />
                ))}
              {post && <SharedPost post={post} />}
              {deleted ? <p className="is-gone">Message deleted</p> : text && <p>{renderRichContent(text)}</p>}
            </div>
          )}
        </div>
        {!deleted && !waiting && (
          <Menu
            label="Message"
            align={mine ? 'end' : 'start'}
            className="message-menu"
            trigger={(props) => (
              <button {...props} className="icon-button" aria-label={`Options for the message from ${time}`}>
                <MoreHorizontal size={19} />
              </button>
            )}
          >
            <p className="menu-note">{time}</p>
            {!closed && (
              <>
                <MenuItem icon={<Reply size={19} />} onSelect={() => onAction('reply', message)}>
                  Reply
                </MenuItem>
                <MenuItem icon={<Heart size={19} />} onSelect={() => onAction('react', message)}>
                  React
                </MenuItem>
              </>
            )}
            {text && (
              <MenuItem
                icon={<Copy size={19} />}
                onSelect={() =>
                  navigator.clipboard.writeText(text).then(
                    () => toast('Copied'),
                    () => toast.error("Couldn't copy the text."),
                  )
                }
              >
                Copy text
              </MenuItem>
            )}
            {mine && text && !closed && (
              <MenuItem icon={<Pencil size={19} />} onSelect={() => onAction('edit', message)}>
                Edit
              </MenuItem>
            )}
            {mine && (
              <>
                <hr />
                <MenuItem danger icon={<Trash2 size={19} />} onSelect={() => onAction('delete', message)}>
                  Delete for everyone
                </MenuItem>
              </>
            )}
          </Menu>
        )}
      </div>
      {!deleted && !!message.reactions?.length && (
        <p className="message-reactions">
          {message.reactions.map(({ emoji, user_ids }) => {
            const on = user_ids.includes(myId);
            const who = whoReacted(user_ids, myId, names);
            return (
              <button
                key={emoji}
                type="button"
                aria-pressed={on}
                disabled={closed}
                title={on ? 'Take your reaction back' : 'React the same'}
                onClick={() => onReact(message, emoji)}
              >
                {emoji} {who}
              </button>
            );
          })}
        </p>
      )}
      {status && <p className="message-status">{status}</p>}
      {children}
    </div>
  );
});
