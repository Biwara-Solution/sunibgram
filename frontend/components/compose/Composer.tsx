'use client';

import { useRouter } from 'next/navigation';
import { useRef, useState } from 'react';
import { toast } from 'sonner';
import { AlertTriangle, Calendar, Check, ChevronDown, ChevronRight, Clock, X } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask, Modal } from '@/components/ui/Modal';
import { Switch } from '@/components/ui/Switch';
import { PostHead, PostPhoto, PostText } from '@/components/post/PostParts';
import { PostMedia } from '@/components/post/PostMedia';
import { QuotedPost } from '@/components/post/QuotedPost';
import { Avatar } from '@/components/shared/Avatar';
import { FacultyTag } from '@/components/shared/FacultyTag';
import { useJoinedCommunities } from '@/hooks/useCommunities';
import { useCreatePost } from '@/hooks/useCreatePost';
import { useJoinedEvents } from '@/hooks/useEvents';
import { useMyProfile } from '@/hooks/useMyProfile';
import { deleteDraft, saveDraft, type Draft } from '@/lib/drafts';
import { errorText } from '@/lib/errorText';
import { REPLY_CHOICES } from '@/lib/services/threads';
import { postIdOf } from '@/lib/threadCache';
import { shortTimeAgo } from '@/lib/utils';
import { useAuthStore } from '@/stores/authStore';
import { useComposeStore, type ComposeTarget } from '@/stores/composeStore';
import { Drafts } from './Drafts';
import { canSend, forgetPreviews, hasContent, newChoice, newPart, type ChangePart, type Part } from './parts';
import { PartFields } from './PartFields';
import { offWhile } from '@/lib/offWhile';

const MAX_PARTS = 10;
const DAY_EXPLAINED = 'day-post-explained';

/** The window for a new post, a reply, or several posts in one thread. */
export function Composer() {
  const target = useComposeStore((s) => s.target);
  return target ? <ComposerWindow target={target} /> : null;
}

function ComposerWindow({ target }: { target: ComposeTarget }) {
  const { replyTo } = target;
  const router = useRouter();
  const close = useComposeStore((s) => s.closeCompose);
  const user = useAuthStore((s) => s.user);
  const { data: me } = useMyProfile();
  const { data: communities } = useJoinedCommunities();
  const { data: events = [] } = useJoinedEvents();
  const create = useCreatePost();

  const [parts, setParts] = useState<Part[]>(() => [target.again?.part ?? newPart()]);
  const [mentions, setMentions] = useState(() => target.again?.mentions ?? new Map<string, number>());
  const [community, setCommunity] = useState(target.community);
  const [event, setEvent] = useState(target.event);
  const [quote, setQuote] = useState(target.quote);
  const [replies, setReplies] = useState(REPLY_CHOICES[0].value);
  const [day, setDay] = useState(!!target.again);
  const [parentId, setParentId] = useState<number>();
  const [draftId, setDraftId] = useState<string>();
  const [opened, setOpened] = useState<'drafts' | 'leave' | 'day'>();
  const [draftError, setDraftError] = useState('');
  /** A community that was picked while a poll is written. */
  const [pollWouldGo, setPollWouldGo] = useState<NonNullable<ComposeTarget['community']>>();
  const body = useRef<HTMLDivElement>(null);

  const username = user?.username ?? '';
  const isWritten = parts.some(hasContent);
  const isRest = parentId !== undefined;
  const dayProblem = !day
    ? ''
    : parts[0].poll
      ? 'Remove the poll to use 24 hours.'
      : community
        ? 'Posts in a community stay. Choose Everyone to use 24 hours.'
        : parts.length > 1
          ? 'Only one post at a time. Remove the others to use 24 hours.'
          : '';
  const ready = parts.every(canSend) && !dayProblem && !create.isPending;
  const title = replyTo ? 'Reply' : quote ? 'Quote' : parts.length > 1 ? 'New thread' : 'New post';

  const change = (id: string): ChangePart => (edit) =>
    setParts((list) => list.map((p) => (p.id === id ? edit(p) : p)));

  const leave = () => {
    parts.forEach(forgetPreviews);
    close();
  };

  const askToLeave = () => {
    // What is on its way cannot be taken back.
    if (create.isPending) return;
    if (isWritten) setOpened('leave');
    else leave();
  };

  const send = () => {
    if (!ready || !user) return;
    create.mutate(
      {
        parts, mentions, replyTo, quote, community, event, parentId,
        replyPermission: replies,
        day,
        onSent: (part, id) => {
          forgetPreviews(part);
          setParentId(id);
          setParts((list) => list.filter((p) => p.id !== part.id));
        },
      },
      {
        onSuccess: (id) => {
          if (draftId) deleteDraft(user.id, draftId);
          close();
          toast('Posted', { action: { label: 'View', onClick: () => router.push(`/thread/${id}`) } });
        },
      },
    );
  };

  const keep = () => {
    try {
      saveDraft(user!.id, {
        id: draftId ?? `${Date.now()}`,
        savedAt: Date.now(),
        parts: parts.map(({ text, poll }) => ({
          text,
          poll: poll && { labels: poll.choices.map((c) => c.label), hours: poll.hours },
        })),
        mentions: [...mentions],
        community,
        event,
        quote,
        replyPermission: replies,
        day,
      });
      leave();
      toast('Saved to drafts');
    } catch {
      setDraftError("Couldn't save the draft. This browser has no space left for it.");
    }
  };

  const restore = (draft: Draft) => {
    setParts(
      draft.parts.map(({ text, poll }) => ({
        ...newPart(text),
        poll: poll && { choices: poll.labels.map(newChoice), hours: poll.hours },
      })),
    );
    setMentions(new Map(draft.mentions));
    setCommunity(draft.community);
    setEvent(draft.event);
    setQuote(draft.quote);
    setReplies(draft.replyPermission);
    setDay(!!draft.day);
    setDraftId(draft.id);
    setOpened(undefined);
  };

  const postTo = (chosen: NonNullable<ComposeTarget['community']>) => {
    setCommunity(chosen);
    // Polls are only for posts to everyone.
    setParts((list) => list.map((p) => ({ ...p, poll: undefined })));
  };

  const addPart = () => {
    setParts((list) => [...list, newPart()]);
    requestAnimationFrame(() => body.current?.querySelector<HTMLElement>('.compose-part:last-of-type textarea')?.focus());
  };

  const whereTo = !replyTo && !isRest && (
    <>
      <ChevronRight size={13} aria-label="to" />
      <Menu
        label="Post to"
        align="start"
        width={280}
        trigger={(props) => (
          <button {...props} className="compose-where">
            <span className="truncate">{community?.name ?? 'Everyone'}</span>
            <ChevronDown size={15} />
          </button>
        )}
      >
        <MenuItem checked={!community} icon={!community && <Check size={18} />} onSelect={() => setCommunity(undefined)}>
          <span className="menu-lines">
            Everyone <small>Any student can see it</small>
          </span>
        </MenuItem>
        {communities?.map(({ community_id: id, community_name: name }) => (
          <MenuItem
            key={id}
            checked={community?.id === id}
            icon={community?.id === id && <Check size={18} />}
            onSelect={() => {
              const written = parts.some((p) => p.poll?.choices.some((c) => c.label.trim() || c.image));
              if (written) setPollWouldGo({ id, name });
              else postTo({ id, name });
            }}
          >
            <span className="menu-lines">
              <span className="truncate">{name}</span> <small>Members of the community</small>
            </span>
          </MenuItem>
        ))}
      </Menu>
    </>
  );

  const linkEvent = !replyTo && !isRest && !event && events.length > 0 && (
    <Menu
      label="Link an event"
      align="start"
      width={280}
      trigger={(props) => (
        <button {...props} className="icon-button" aria-label="Link an event" title="Link an event">
          <Calendar size={21} />
        </button>
      )}
    >
      {events.map((e) => (
        <MenuItem key={e.id} onSelect={() => setEvent({ id: e.id, name: e.title })}>
          <span className="truncate">{e.title}</span>
        </MenuItem>
      ))}
    </Menu>
  );

  const forADay = !replyTo && !isRest && !day && (
    <button
      type="button"
      className="icon-button"
      aria-label="Gone after 24 hours"
      title="Gone after 24 hours"
      onClick={() => (localStorage.getItem(DAY_EXPLAINED) ? setDay(true) : setOpened('day'))}
    >
      <Clock size={21} />
    </button>
  );

  const footer = (
    <>
      {create.isError ? (
        <p role="alert" className="compose-failed">
          <AlertTriangle size={18} />
          {isRest ? 'Only a part was sent.' : 'Not sent.'} {errorText(create.error, 'Something went wrong.')}
        </p>
      ) : replyTo || isRest ? null : day ? (
        <p className="compose-note">Moves to your archive tomorrow</p>
      ) : community ? (
        <p className="compose-note">Members can reply</p>
      ) : (
        <Menu
          label="Who can reply"
          align="start"
          width={300}
          trigger={(props) => (
            <button {...props} className="button is-plain">
              {REPLY_CHOICES.find((r) => r.value === replies)?.label}
              <ChevronDown size={17} />
            </button>
          )}
        >
          {REPLY_CHOICES.map(({ value, label }) => (
            <MenuItem
              key={value}
              checked={replies === value}
              icon={replies === value && <Check size={18} />}
              onSelect={() => setReplies(value)}
            >
              {label}
            </MenuItem>
          ))}
        </Menu>
      )}
      <button type="button" className="button is-solid" style={{ marginLeft: 'auto' }} {...offWhile(!ready)} onClick={send}>
        {create.isPending ? 'Posting' : create.isError ? 'Send again' : 'Post'}
      </button>
    </>
  );

  return (
    <>
      <Modal
        title={title}
        closeLabel="Cancel"
        className="dialog is-compose"
        onClose={askToLeave}
        action={
          user && !replyTo && !isWritten && !target.event && !target.quote && (
            <button type="button" className="button is-plain" onClick={() => setOpened('drafts')}>
              Drafts
            </button>
          )
        }
        footer={footer}
      >
        <div ref={body} className="compose">
          {replyTo && (
            <div className="post-row" data-line>
              <PostPhoto author={replyTo.author} />
              <div className="post-parent">
                <PostHead
                  id={replyTo.id}
                  author={replyTo.author}
                  time={shortTimeAgo(replyTo.time_ago)}
                  exactTime={replyTo.created_at}
                />
                <PostText text={replyTo.content} />
                <PostMedia media={replyTo.media} author={replyTo.author.username} />
              </div>
            </div>
          )}
          {parts.map((part, i) => (
            <div key={part.id} className="post-row compose-part" data-line={((!replyTo && !quote) || i < parts.length - 1) || undefined}>
              <span className="post-photo">
                <Avatar username={username} avatarUrl={me?.avatar} size={36} />
              </span>
              <div>
                <div className="post-head">
                  <span className="post-name">{username}</span>
                  <FacultyTag name={me?.faculty?.faculty_name} />
                  {i === 0 && whereTo}
                  {parts.length > 1 && (
                    <button
                      type="button"
                      className="icon-button post-menu"
                      aria-label={`Remove post ${i + 1}`}
                      onClick={() => {
                        forgetPreviews(part);
                        setParts((list) => list.filter((p) => p.id !== part.id));
                      }}
                    >
                      <X size={18} />
                    </button>
                  )}
                </div>
                <PartFields
                  part={part}
                  onChange={change(part.id)}
                  mentions={mentions}
                  label={replyTo ? 'Your reply' : parts.length > 1 ? `Post ${i + 1}` : 'Your post'}
                  placeholder={replyTo ? `Reply to ${replyTo.author.username}` : quote ? 'Add your own words' : i === 0 ? 'What is happening on campus?' : 'Say more'}
                  autoFocus={i === 0}
                  allowPoll={i === 0 && !replyTo && !quote && !community && !isRest && !day}
                  tools={
                    i === 0 && (
                      <>
                        {linkEvent}
                        {forADay}
                      </>
                    )
                  }
                />
                {quote && <QuotedPost id={postIdOf(quote)} post={quote} still />}
                {i === 0 && event && !isRest && (
                  <p className="post-event">
                    <Calendar size={20} />
                    <span className="truncate">{event.name}</span>
                    {!target.event && (
                      <button type="button" className="icon-button" aria-label="Remove the event" onClick={() => setEvent(undefined)}>
                        <X size={18} />
                      </button>
                    )}
                  </p>
                )}
              </div>
            </div>
          ))}
          {!replyTo && !quote && !day && parts.length < MAX_PARTS && (
            <button type="button" className="compose-more" disabled={!parts.every(hasContent)} onClick={addPart}>
              <Avatar username={username} avatarUrl={me?.avatar} size={20} />
              Add another post to this thread
            </button>
          )}
          {day && (
            <div className="compose-day">
              <Clock size={20} />
              <div>
                <b>Gone after 24 hours</b>
                <p role="status" className={dayProblem ? 'error-text' : undefined}>
                  {dayProblem || 'Replies come to you as messages'}
                </p>
              </div>
              <Switch label="Gone after 24 hours" checked onChange={setDay} />
            </div>
          )}
        </div>
      </Modal>
      {opened === 'drafts' && user && (
        <Drafts userId={user.id} onPick={restore} onClose={() => setOpened(undefined)} />
      )}
      {opened === 'day' && (
        <Ask
          title="Gone after 24 hours"
          text="It moves to your archive. Someone can still take a screenshot."
          ok="Got it"
          no="Do not use"
          onOk={() => {
            localStorage.setItem(DAY_EXPLAINED, 'yes');
            setDay(true);
            setOpened(undefined);
          }}
          onClose={() => setOpened(undefined)}
        />
      )}
      {pollWouldGo && (
        <Ask
          danger
          title="Remove the poll?"
          text="Polls are only for posts to everyone."
          ok="Remove the poll"
          onOk={() => {
            postTo(pollWouldGo);
            setPollWouldGo(undefined);
          }}
          onClose={() => setPollWouldGo(undefined)}
        />
      )}
      {opened === 'leave' &&
        (replyTo || isRest ? (
          <Ask
            danger
            title={replyTo ? 'Discard this reply?' : 'Discard the rest?'}
            text={isRest ? 'The posts that were sent stay.' : undefined}
            ok="Discard"
            onOk={leave}
            onClose={() => setOpened(undefined)}
          />
        ) : (
          <Ask
            title="Save to drafts?"
            text={
              parts.some((p) => p.files.length > 0 || p.preparing || p.poll?.choices.some((c) => c.image))
                ? 'You can finish this post later. The photos are not saved.'
                : 'You can finish this post later.'
            }
            ok="Save"
            other={{ label: "Don't save", onClick: leave }}
            error={draftError}
            onOk={keep}
            onClose={() => setOpened(undefined)}
          />
        ))}
    </>
  );
}
