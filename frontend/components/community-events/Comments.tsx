'use client';

import Link from 'next/link';
import { useRef, useState } from 'react';
import { toast } from 'sonner';
import { EmojiPanel } from '@/components/compose/EmojiPanel';
import { MentionField, type MentionFieldHandle } from '@/components/compose/MentionField';
import { PostText } from '@/components/post/PostParts';
import { Avatar } from '@/components/shared/Avatar';
import { EndlessList } from '@/components/shared/EndlessList';
import { MoreHorizontal, Pencil, Pin, PinOff, Smile, Trash2 } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask } from '@/components/ui/Modal';
import { useChangeComments, useCommunityEventComments } from '@/hooks/useCommunityEvents';
import { useMyProfile } from '@/hooks/useMyProfile';
import { errorText } from '@/lib/errorText';
import { decodeMentionsForEditing, encodeMentions } from '@/lib/mentions';
import type { CommunityEvent, CommunityEventComment } from '@/lib/services/communityEvents';
import { shortTimeAgo, timeAgo } from '@/lib/utils';
import { useAuthStore } from '@/stores/authStore';
import { offWhile } from '@/lib/offWhile';

const MAX_LENGTH = 2000;

export function Comments({ event }: { event: CommunityEvent }) {
  const { id, pinned_comment: pinned, comment_count: count, invitees } = event;
  const username = useAuthStore((s) => s.user?.username) ?? '';
  const { data: me } = useMyProfile();
  const query = useCommunityEventComments(id);
  const change = useChangeComments(id);
  // A new key empties the field after a comment was sent.
  const [sent, setSent] = useState(0);

  return (
    <section>
      <header className="search-title">
        <h2>{count === 0 ? 'Comments' : `${count} ${count === 1 ? 'comment' : 'comments'}`}</h2>
      </header>
      <div className="reply-box post-row">
        <Avatar username={username} avatarUrl={me?.avatar} size={36} />
        <CommentField
          key={sent}
          label="Your comment"
          ok={change.isPending ? 'Sending' : 'Send'}
          hint={invitees.length > 1 ? 'Write @all to tell everyone who is invited.' : undefined}
          busy={change.isPending}
          error={change.isError ? `Not sent. ${errorText(change.error)}` : undefined}
          onSend={(add) => change.mutate({ add }, { onSuccess: () => setSent((n) => n + 1) })}
        />
      </div>
      {pinned && <Comment event={event} comment={pinned} isPinned />}
      <EndlessList
        query={query}
        id={(comment) => comment.id}
        row={(comment) => (comment.id === pinned?.id ? null : <Comment event={event} comment={comment} />)}
        empty={<Empty title="No comments yet" text="Ask or tell something about this event." />}
      />
    </section>
  );
}

function Comment({ event, comment, isPinned }: { event: CommunityEvent; comment: CommunityEventComment; isPinned?: boolean }) {
  const { author, content, created_at: createdAt } = comment;
  const isMine = useAuthStore((s) => s.user?.id) === author.user_id;
  const change = useChangeComments(event.id);
  const [opened, setOpened] = useState<'edit' | 'delete'>();
  const close = () => setOpened(undefined);
  const pin = () =>
    change.mutate(
      { pin: comment, on: !isPinned },
      {
        onSuccess: () => toast(isPinned ? 'Unpinned' : 'Pinned'),
        onError: (error) => toast.error(errorText(error, "Couldn't change the pin")),
      },
    );

  return (
    <article className="post comment">
      {isPinned && (
        <p className="post-note">
          <Pin size={15} /> Pinned
        </p>
      )}
      <div className="post-row">
        <Avatar username={author.username} avatarUrl={author.avatar_url} size={36} />
        <div>
          <div className="post-head">
            <Link href={`/profile/${author.user_id}`} className="post-name link">
              {author.username}
            </Link>
            <time className="post-time" title={createdAt}>{shortTimeAgo(timeAgo(createdAt))}</time>
            {(isMine || event.is_admin) && (
              <Menu
                label="Comment"
                className="post-menu"
                trigger={(props) => (
                  <button {...props} className="icon-button" aria-label="More options for this comment">
                    <MoreHorizontal size={20} />
                  </button>
                )}
              >
                {event.is_admin && (
                  <MenuItem icon={isPinned ? <PinOff size={19} /> : <Pin size={19} />} onSelect={pin}>
                    {isPinned ? 'Unpin' : 'Pin'}
                  </MenuItem>
                )}
                {isMine && (
                  <MenuItem icon={<Pencil size={19} />} onSelect={() => setOpened('edit')}>
                    Edit
                  </MenuItem>
                )}
                <MenuItem danger icon={<Trash2 size={19} />} onSelect={() => setOpened('delete')}>
                  Delete
                </MenuItem>
              </Menu>
            )}
          </div>
          {opened === 'edit' ? (
            <CommentField
              label="Edit your comment"
              start={content}
              ok={change.isPending ? 'Saving' : 'Save'}
              busy={change.isPending}
              error={change.isError ? `Not saved. ${errorText(change.error)}` : undefined}
              onCancel={close}
              onSend={(text) => change.mutate({ edit: comment.id, content: text }, { onSuccess: close })}
            />
          ) : (
            <PostText text={content} />
          )}
        </div>
      </div>
      {opened === 'delete' && (
        <Ask
          danger
          title="Delete this comment?"
          text="You cannot undo this."
          ok="Delete comment"
          busy={change.isPending}
          error={change.isError ? errorText(change.error, "Couldn't delete it. Try again.") : undefined}
          onOk={() => change.mutate({ remove: comment.id }, { onSuccess: () => toast('Comment deleted') })}
          onClose={close}
        />
      )}
    </article>
  );
}

interface CommentFieldProps {
  label: string;
  /** The text to change. */
  start?: string;
  ok: string;
  hint?: string;
  busy: boolean;
  error?: string;
  onSend: (content: string) => void;
  onCancel?: () => void;
}

function CommentField({ label, start = '', ok, hint, busy, error, onSend, onCancel }: CommentFieldProps) {
  const [{ text: before, mentionMap }] = useState(() => decodeMentionsForEditing(start));
  const [text, setText] = useState(before);
  const [showEmoji, setShowEmoji] = useState(false);
  const field = useRef<MentionFieldHandle>(null);
  const content = encodeMentions(text.trim(), mentionMap);
  const isTooLong = [...content].length > MAX_LENGTH; // An emoji counts as one, as on the server.
  return (
    <div>
      <MentionField
        ref={field}
        value={text}
        onChange={setText}
        mentions={mentionMap}
        label={label}
        placeholder={onCancel ? undefined : 'Write a comment'}
        autoFocus={!!onCancel}
      />
      <div className="part-tools">
        <button
          type="button"
          className="icon-button"
          aria-label="Add an emoji"
          title="Add an emoji"
          aria-expanded={showEmoji}
          onClick={() => setShowEmoji(!showEmoji)}
        >
          <Smile size={21} />
        </button>
        {onCancel && (
          <button type="button" className="button is-small" style={{ marginLeft: 'auto', marginRight: 8 }} {...offWhile(busy)} onClick={onCancel}>
            Cancel
          </button>
        )}
        <button
          type="button"
          className="button is-solid is-small"
          style={onCancel ? undefined : { marginLeft: 'auto' }}
          {...offWhile(!content || content === start || isTooLong || busy)}
          onClick={() => onSend(content)}
        >
          {ok}
        </button>
      </div>
      {showEmoji && <EmojiPanel onEmoji={(emoji) => field.current?.insert(emoji)} />}
      {isTooLong || error ? (
        <p role="alert" className="error-text">
          {isTooLong ? 'A comment can have 2,000 characters at most.' : error}
        </p>
      ) : (
        hint && <p className="comment-hint">{hint}</p>
      )}
    </div>
  );
}
