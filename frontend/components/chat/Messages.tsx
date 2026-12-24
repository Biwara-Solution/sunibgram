'use client';

import { Fragment, useMemo, useRef, type ReactNode } from 'react';
import { AlertTriangle } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import type { useChatMessages } from '@/hooks/chat/useChatMessages';
import { useInfiniteScroll } from '@/hooks/useInfiniteScroll';
import { clock, dayText } from '@/lib/chatText';
import type { ChatMessage, OutgoingMessage } from '@/lib/services/chat';
import { parseTime } from '@/lib/utils';
import { useChatStore } from '@/stores/chatStore';
import { Message, type MessageAction } from './Message';

interface MessagesProps {
  query: ReturnType<typeof useChatMessages>;
  /** Newest first. */
  outgoing: OutgoingMessage[];
  myId: number;
  isGroup: boolean;
  /** The names of the people in the conversation. */
  names: Map<number, string>;
  roomId: number;
  closed: boolean;
  onAction: (action: MessageAction, message: ChatMessage) => void;
  onReact: (message: ChatMessage, emoji: string) => void;
  onSendAgain: (message: OutgoingMessage) => void;
  onDiscard: (message: OutgoingMessage) => void;
}

function whoReacted(ids: number[], myId: number, names: Map<number, string>): string {
  const others = ids.filter((id) => id !== myId).map((id) => names.get(id) ?? 'Someone who left');
  const [first, ...rest] = ids.includes(myId) ? ['You', ...others] : others;
  if (rest.length === 0) return first;
  return rest.length === 1 ? `${first} and ${rest[0]}` : `${first} and ${rest.length} others`;
}

/** "Read 14:30" for two people. In a group it only says when everyone has read it. */
function readText(message: ChatMessage, isGroup: boolean, readUpTo: number, readAt?: string): string {
  if (message.chat_id > readUpTo) return 'Sent';
  if (isGroup) return 'Read by everyone';
  const when = readAt && readAt >= message.created_at ? parseTime(readAt) : undefined;
  if (!when) return 'Read';
  const day = dayText(when);
  return day === 'Today' ? `Read ${clock(when)}` : `Read ${day === 'Yesterday' ? 'yesterday' : day}`;
}

/** Alone here, so a typing event does not draw every message again. */
function Typing({ roomId, myId, names }: { roomId: number; myId: number; names: Map<number, string> }) {
  const ids = useChatStore((s) => s.typingByRoom[roomId]);
  const typing = ids?.filter((id) => id !== myId) ?? [];
  return (
    <p role="status" className="message-typing">
      {typing.length === 1 && `${names.get(typing[0]) ?? 'Someone'} is typing`}
      {typing.length > 1 && `${typing.length} people are typing`}
    </p>
  );
}

export function Messages({
  query, outgoing, myId, isGroup, names, roomId, closed, onAction, onReact, onSendAgain, onDiscard,
}: MessagesProps) {
  const box = useRef<HTMLDivElement>(null);
  const { data, isError, isLoading, hasNextPage, isFetchingNextPage, isFetchNextPageError, fetchNextPage, refetch } = query;
  const older = useInfiniteScroll({
    enabled: !!data && !isFetchNextPageError,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: fetchNextPage,
    root: box,
  });
  const saved = useMemo(() => data?.pages.flatMap((page) => page.data) ?? [], [data]);
  const loaded = useMemo(() => new Set(saved.map((m) => m.chat_id)), [saved]);

  if (isLoading) {
    return (
      <div role="status" aria-label="Loading messages" className="messages-loading">
        {[46, 30, 62, 38, 24].map((width, i) => (
          <span key={width} className="bone" style={{ width: `${width}%`, alignSelf: i % 2 ? 'flex-end' : undefined }} />
        ))}
      </div>
    );
  }
  if (isError && !data) {
    return (
      <div className="messages-middle">
        <Empty icon={<AlertTriangle size={26} />} title="Couldn't load messages">
          <button type="button" className="button is-solid" onClick={() => void refetch()}>
            Try again
          </button>
        </Empty>
      </div>
    );
  }

  const { read_up_to: readUpTo = 0, read_at: readAt } = data?.pages[0].meta ?? {};
  const all: (ChatMessage | OutgoingMessage)[] = [...outgoing, ...saved].reverse();
  const myNewest = outgoing.length > 0 ? undefined : saved.find((m) => m.sender.id === myId && !m.deleted_at)?.chat_id;

  const under = (m: ChatMessage | OutgoingMessage): ReactNode => {
    if ('files' in m) {
      return m.problem ? (
        <p role="alert" className="message-status">
          <b>{m.problem}</b>
          <button type="button" onClick={() => onSendAgain(m)}>
            Send again
          </button>
          <button type="button" onClick={() => onDiscard(m)}>
            Delete
          </button>
        </p>
      ) : (
        <p className="message-status">Sending</p>
      );
    }
    if (m.deleted_at) return null;
    const read = m.chat_id === myNewest && readText(m, isGroup, readUpTo, readAt);
    const status = m.is_edited ? (read ? `Edited, ${read.toLowerCase()}` : 'Edited') : read;
    return (
      <>
        {!!m.reactions?.length && (
          <p className="message-reactions">
            {m.reactions.map(({ emoji, user_ids }) => {
              const on = user_ids.includes(myId);
              const who = whoReacted(user_ids, myId, names);
              return (
                <button
                  key={emoji}
                  type="button"
                  aria-pressed={on}
                  disabled={closed}
                  title={on ? 'Take your reaction back' : 'React the same'}
                  onClick={() => onReact(m, emoji)}
                >
                  {emoji} {who}
                </button>
              );
            })}
          </p>
        )}
        {status && <p className="message-status">{status}</p>}
      </>
    );
  };

  return (
    // Turned around, the box starts at the newest message and stays put when older ones load above.
    <div ref={box} className="messages-scroll">
      <div role="log" aria-label="Messages">
        <div ref={older} />
        {isFetchNextPageError && (
          <p className="messages-day">
            Couldn&apos;t load older messages.{' '}
            <button type="button" className="link" onClick={() => void fetchNextPage()}>
              Try again
            </button>
          </p>
        )}
        {all.length === 0 && (
          <p className="messages-day">
            {isGroup ? 'No messages yet. Everyone in the group sees what you write.' : 'No messages yet. Write the first one.'}
          </p>
        )}
        {all.map((m, i) => {
          const before = all[i - 1];
          const day = dayText(parseTime(m.created_at));
          const newDay = !before || dayText(parseTime(before.created_at)) !== day;
          const mine = m.sender.id === myId;
          const first = newDay || before.sender.id !== m.sender.id;
          return (
            <Fragment key={m.chat_id}>
              {newDay && <p className="messages-day">{day}</p>}
              <Message
                message={m}
                mine={mine}
                first={first}
                named={isGroup && !mine && first}
                canJump={!!m.reply_to && loaded.has(m.reply_to.chat_id)}
                closed={closed}
                onAction={onAction}
              >
                {under(m)}
              </Message>
            </Fragment>
          );
        })}
        <Typing roomId={roomId} myId={myId} names={names} />
      </div>
    </div>
  );
}
