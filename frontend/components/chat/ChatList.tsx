'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { toast } from 'sonner';
import { Avatar } from '@/components/shared/Avatar';
import { FacultyTag } from '@/components/shared/FacultyTag';
import { AlertTriangle, BellOff, MessageSquare, Search } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { useChatRooms } from '@/hooks/chat/useChatRooms';
import { useCreatePrivateRoom } from '@/hooks/chat/useCreateChatRoom';
import { useInfiniteScroll } from '@/hooks/useInfiniteScroll';
import { usePeopleHints } from '@/hooks/useSearch';
import { useDebouncedValue } from '@/hooks/useSearchShareUsers';
import { lastLine, roomName, shortWhen } from '@/lib/chatText';
import { errorText } from '@/lib/errorText';
import type { ChatRoom } from '@/lib/services/chat';
import { parseTime } from '@/lib/utils';
import { useAuthStore } from '@/stores/authStore';
import { useChatStore } from '@/stores/chatStore';
import { offWhile } from '@/lib/offWhile';

function RoomRow({ room, openId, myId }: { room: ChatRoom; openId: number | null; myId?: number }) {
  const typing = useChatStore((s) => s.typingByRoom[room.room_id]?.some((id) => id !== myId));
  const name = roomName(room);
  const isGroup = room.type === 'group';
  const count = room.room_id === openId ? 0 : room.unread_count;
  const last = room.last_message;
  return (
    <Link
      href={`/messages?room=${room.room_id}`}
      prefetch={false}
      // Beside an open conversation, Back leaves Messages and does not go through all of them.
      replace={!!openId}
      scroll={false}
      className={`chat-row${count > 0 ? ' is-unread' : ''}`}
      aria-current={room.room_id === openId ? 'page' : undefined}
    >
      <Avatar
        username={name}
        avatarUrl={room.other_user?.avatar_url ?? room.avatar_url}
        size={44}
        className={isGroup ? 'is-square' : undefined}
      />
      <span className="chat-row-text">
        <b className="truncate">{name}</b>
        <span className="truncate">{typing ? (isGroup ? 'Someone is typing' : 'Typing') : lastLine(room, myId)}</span>
      </span>
      <span className="chat-row-end">
        {last && <time>{shortWhen(parseTime(last.created_at))}</time>}
        {count > 0 ? (
          <span className="count-badge">
            {count > 99 ? '99+' : count}
            <span className="sr-only"> unread</span>
          </span>
        ) : (
          room.is_muted && <BellOff size={15} aria-label="Muted" />
        )}
      </span>
    </Link>
  );
}

/** Someone found by the search. A conversation that exists already opens again. */
function PeopleFound({ words, rooms, openId }: { words: string; rooms: ChatRoom[]; openId: number | null }) {
  const router = useRouter();
  const myId = useAuthStore((s) => s.user?.id);
  const open = useCreatePrivateRoom();
  const { data, isLoading, isError, refetch } = usePeopleHints(words);
  const known = new Set(rooms.map((r) => r.other_user?.user_id));
  const people = (data?.data ?? []).filter((p) => p.userId !== myId && !known.has(p.userId));

  if (isLoading) return <RowsLoading />;
  if (isError) {
    return (
      <p role="alert" className="messages-day">
        Couldn&apos;t search people.{' '}
        <button type="button" className="link" onClick={() => void refetch()}>
          Try again
        </button>
      </p>
    );
  }
  if (people.length === 0) {
    return rooms.length === 0 ? <Empty title="Nothing found" text={`No person or conversation with “${words}”.`} /> : null;
  }
  return people.map((p) => (
    <button
      key={p.userId}
      type="button"
      className="chat-row"
      {...offWhile(open.isPending)}
      onClick={() =>
        open.mutate(p.userId, {
          onSuccess: ({ room_id }) => router[openId ? 'replace' : 'push'](`/messages?room=${room_id}`),
          onError: (error) => toast.error(errorText(error, "Couldn't open the conversation.")),
        })
      }
    >
      <Avatar username={p.username} avatarUrl={p.userProfilePic} size={44} />
      <span className="chat-row-text">
        <span className="chat-row-name">
          <b className="truncate">{p.username}</b>
          <FacultyTag name={p.faculty} />
        </span>
        <span className="truncate">{p.name}</span>
      </span>
    </button>
  ));
}

function RowsLoading() {
  return (
    <div role="status" aria-label="Loading">
      {[0, 1, 2].map((i) => (
        <div key={i} className="chat-row">
          <span className="bone" style={{ width: 44, height: 44, borderRadius: '50%' }} />
          <span className="chat-row-text" style={{ display: 'grid', gap: 8 }}>
            <span className="bone" style={{ width: '40%', height: 12 }} />
            <span className="bone" style={{ width: '72%', height: 12 }} />
          </span>
        </div>
      ))}
    </div>
  );
}

export function ChatList({ openId, onNew }: { openId: number | null; onNew: () => void }) {
  const myId = useAuthStore((s) => s.user?.id);
  const { data: rooms, isError, refetch, hasNextPage, isFetchingNextPage, fetchNextPage } = useChatRooms();
  const [text, setText] = useState('');
  const words = text.trim();
  const slowWords = useDebouncedValue(words, 200);
  const more = useInfiniteScroll({
    enabled: !!rooms && !words,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: fetchNextPage,
  });

  if (!rooms) {
    return isError ? (
      <Empty icon={<AlertTriangle size={26} />} title="Couldn't load messages">
        <button type="button" className="button is-solid" onClick={() => void refetch()}>
          Try again
        </button>
      </Empty>
    ) : (
      <RowsLoading />
    );
  }

  // shortcut: searches the groups that are loaded, add a search on the server when people have more than 30 chats.
  const shown = words
    ? rooms.filter((r) =>
        [roomName(r), r.other_user?.name].some((name) => name?.toLowerCase().includes(words.toLowerCase())),
      )
    : rooms;

  return (
    <>
      <label className="search-field">
        <Search size={18} />
        <input
          type="search"
          aria-label="Search people or conversations"
          placeholder="Search people or conversations"
          value={text}
          onChange={(e) => setText(e.target.value)}
        />
      </label>
      <nav aria-label="Conversations">
        {shown.map((room) => (
          <RoomRow key={room.room_id} room={room} openId={openId} myId={myId} />
        ))}
      </nav>
      {words && slowWords && <PeopleFound words={slowWords} rooms={shown} openId={openId} />}
      {!words && rooms.length === 0 && (
        <Empty icon={<MessageSquare size={26} />} title="No messages yet" text="Start with someone you follow.">
          <button type="button" className="button is-solid" onClick={onNew}>
            New message
          </button>
        </Empty>
      )}
      <div ref={more} />
      {isFetchingNextPage && <RowsLoading />}
    </>
  );
}
