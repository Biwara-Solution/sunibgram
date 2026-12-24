'use client';

import dynamic from 'next/dynamic';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useCallback, useEffect, useMemo, useRef, useState, useSyncExternalStore } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { EmojiPanel } from '@/components/compose/EmojiPanel';
import type { Attachment } from '@/components/compose/parts';
import { Avatar } from '@/components/shared/Avatar';
import { FacultyTag } from '@/components/shared/FacultyTag';
import { AlertTriangle, ArrowLeft, Ban, Bell, BellOff, MoreHorizontal, Settings, User } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask, Modal } from '@/components/ui/Modal';
import { setRoomUnread } from '@/hooks/chat/chatCache';
import { useChatMessages } from '@/hooks/chat/useChatMessages';
import { useChatRoom } from '@/hooks/chat/useChatRooms';
import { useDeleteMessage } from '@/hooks/chat/useDeleteMessage';
import { useGroupMembers } from '@/hooks/chat/useGroupMembers';
import { useMarkRead } from '@/hooks/chat/useMarkRead';
import { useMuteRoom } from '@/hooks/chat/useMuteRoom';
import { useAddReaction, useRemoveReaction, useSwapReaction } from '@/hooks/chat/useReactToMessage';
import { discardOutgoing, useSendMessage } from '@/hooks/chat/useSendMessage';
import { useAccountAction } from '@/hooks/useAccountAction';
import { ApiError } from '@/lib/api';
import { peopleCount, roomName } from '@/lib/chatText';
import type { ChatMessage, ChatRoom, OutgoingMessage } from '@/lib/services/chat';
import { useAuthStore } from '@/stores/authStore';
import { useChatStore } from '@/stores/chatStore';
import type { MessageAction } from './Message';
import { MessageField, type Working } from './MessageField';
import { Messages } from './Messages';

const GroupSettings = dynamic(() => import('./GroupSettings').then((m) => m.GroupSettings), { ssr: false });

const NOBODY: number[] = [];

function onVisibility(change: () => void) {
  document.addEventListener('visibilitychange', change);
  return () => document.removeEventListener('visibilitychange', change);
}

export function Conversation({ roomId }: { roomId: number }) {
  const router = useRouter();
  const { room, error, refetch } = useChatRoom(roomId);
  const name = room && roomName(room);
  const title = useRef<HTMLHeadingElement>(null);

  useEffect(() => {
    if (name) document.title = `${name}, Sunibgram`;
  }, [name]);
  // A phone does not put the cursor in the field, so the keyboard starts at the title there.
  useEffect(() => {
    if (name && !document.activeElement?.closest('.message-field')) title.current?.focus({ preventScroll: true });
  }, [name]);

  const goBack = () => {
    if (window.history.length > 1) router.back();
    else router.push('/messages');
  };

  if (error) {
    const gone = error instanceof ApiError && (error.status === 403 || error.status === 404);
    return (
      <div className="messages-middle">
        {gone ? (
          <Empty title="You are not in this conversation" text="The group was deleted, or you are no longer in it.">
            <Link href="/messages" replace className="button">
              All messages
            </Link>
          </Empty>
        ) : (
          <Empty icon={<AlertTriangle size={26} />} title="Couldn't load messages">
            <button type="button" className="button is-solid" onClick={() => void refetch()}>
              Try again
            </button>
          </Empty>
        )}
      </div>
    );
  }

  return (
    <>
      <header className="chat-head">
        <button type="button" className="icon-button" aria-label="Back" onClick={goBack}>
          <ArrowLeft size={22} />
        </button>
        {room ? (
          <>
            <Avatar
              username={name!}
              avatarUrl={room.other_user?.avatar_url ?? room.avatar_url}
              size={36}
              className={room.type === 'group' ? 'is-square' : undefined}
            />
            <div>
              <h1 ref={title} tabIndex={-1}>
                {room.other_user ? (
                  <Link href={`/profile/${room.other_user.user_id}`} className="link truncate">
                    {name}
                  </Link>
                ) : (
                  <span className="truncate">{name}</span>
                )}
                <FacultyTag name={room.other_user?.faculty_name} />
              </h1>
              <p className="truncate">
                {room.type === 'group' ? peopleCount(room.member_count) : room.other_user?.faculty_name}
              </p>
            </div>
          </>
        ) : (
          <span className="bone" style={{ width: 160, height: 16 }} />
        )}
        {room && <RoomMenu room={room} />}
      </header>
      <Talk key={roomId} roomId={roomId} room={room} />
    </>
  );
}

function RoomMenu({ room }: { room: ChatRoom }) {
  const router = useRouter();
  const mute = useMuteRoom();
  const other = room.other_user;
  const { act } = useAccountAction(other?.user_id ?? 0, other?.username ?? '');
  const [opened, setOpened] = useState<'settings' | 'block'>();
  const close = () => setOpened(undefined);
  return (
    <>
      <Menu
        label="Conversation"
        style={{ marginLeft: 'auto' }}
        trigger={(props) => (
          <button {...props} className="icon-button" aria-label="Conversation options">
            <MoreHorizontal size={22} />
          </button>
        )}
      >
        {other && (
          <MenuItem icon={<User size={19} />} onSelect={() => router.push(`/profile/${other.user_id}`)}>
            Go to profile
          </MenuItem>
        )}
        {room.type === 'group' && (
          <MenuItem icon={<Settings size={19} />} onSelect={() => setOpened('settings')}>
            Group settings
          </MenuItem>
        )}
        <MenuItem
          icon={room.is_muted ? <Bell size={19} /> : <BellOff size={19} />}
          onSelect={() => mute.mutate({ roomId: room.room_id })}
        >
          {room.is_muted ? 'Unmute' : 'Mute'}
        </MenuItem>
        {other && !room.blocked_by && (
          <>
            <hr />
            <MenuItem danger icon={<Ban size={19} />} onSelect={() => setOpened('block')}>
              Block {other.username}
            </MenuItem>
          </>
        )}
      </Menu>
      {opened === 'settings' && <GroupSettings room={room} onClose={close} />}
      {opened === 'block' && other && (
        <Ask
          danger
          title={`Block ${other.username}?`}
          text="You cannot message each other or see each other's posts. They are not told."
          ok="Block"
          onOk={() => {
            act({ kind: 'block', on: true });
            close();
          }}
          onClose={close}
        />
      )}
    </>
  );
}

/** The messages and the field under them. */
function Talk({ roomId, room }: { roomId: number; room?: ChatRoom }) {
  const queryClient = useQueryClient();
  const myId = useAuthStore((s) => s.user?.id) ?? 0;
  const query = useChatMessages(roomId);
  const everyOutgoing = useChatStore((s) => s.outgoing);
  const typingIds = useChatStore((s) => s.typingByRoom[roomId]) ?? NOBODY;
  const isGroup = room?.type === 'group';
  const { data: members } = useGroupMembers(isGroup ? roomId : null);
  const visible = useSyncExternalStore(onVisibility, () => !document.hidden, () => false);
  const talk = useRef<HTMLDivElement>(null);

  const { send, sendAgain } = useSendMessage(roomId);
  const { mutate: markRead } = useMarkRead();
  const remove = useDeleteMessage(roomId);
  const { mutate: addReaction } = useAddReaction(roomId);
  const { mutate: removeReaction } = useRemoveReaction(roomId);
  const { mutate: swapReaction } = useSwapReaction(roomId);

  const [working, setWorking] = useState<Working>();
  const [asked, setAsked] = useState<{ action: 'react' | 'delete'; message: ChatMessage }>();
  const close = () => setAsked(undefined);

  const outgoing = everyOutgoing.filter((m) => m.room_id === roomId);
  const other = room?.other_user;
  const names = useMemo(
    () => new Map((other ? [other] : (members ?? [])).map((p) => [p.user_id, p.username])),
    [other, members],
  );

  const closed = !!room?.blocked_by;
  const unread = room?.unread_count;
  const newestFromOthers = query.data?.pages.flatMap((p) => p.data).find((m) => m.sender.id !== myId)?.chat_id;
  useEffect(() => {
    if (!visible || closed || !newestFromOthers) return;
    setRoomUnread(queryClient, roomId, false);
    markRead({ roomId, chatId: newestFromOthers });
  }, [visible, closed, roomId, newestFromOthers, unread, queryClient, markRead]);

  const onAction = useCallback((action: MessageAction, message: ChatMessage) => {
    if (action === 'reply' || action === 'edit') setWorking({ on: action, message });
    else setAsked({ action, message });
  }, []);
  const stopWorking = useCallback(() => setWorking(undefined), []);

  /** Everyone has one reaction for a message. The same one again takes it back. */
  const react = (message: ChatMessage, emoji: string) => {
    const chatId = message.chat_id;
    const old = message.reactions?.find((r) => r.user_ids.includes(myId))?.emoji;
    if (old === emoji) removeReaction({ chatId, emoji });
    else if (old) swapReaction({ chatId, oldEmoji: old, newEmoji: emoji });
    else addReaction({ chatId, emoji });
  };

  const sendDraft = ({ text, files = [], gif }: { text?: string; files?: Attachment[]; gif?: string }) => {
    const quoted = working?.on === 'reply' ? working.message : undefined;
    send({
      message: text ?? null,
      gif_url: gif,
      files: files.map((f) => f.file),
      media: files.map((f, i) => ({ media_id: -1 - i, url: f.url, media_type: f.file.type, file_size: f.file.size })),
      reply_to: quoted && { chat_id: quoted.chat_id, sender: quoted.sender, message: quoted.message, gif_url: quoted.gif_url },
    });
    stopWorking();
    talk.current?.querySelector('.messages-scroll')?.scrollTo({ top: 0 });
  };

  return (
    <div ref={talk} className="chat-talk">
      <Messages
        query={query}
        outgoing={outgoing}
        myId={myId}
        isGroup={isGroup}
        names={names}
        typing={typingIds.filter((id) => id !== myId).map((id) => names.get(id) ?? 'Someone')}
        closed={closed}
        onAction={onAction}
        onReact={react}
        onSendAgain={(m: OutgoingMessage) => sendAgain(m)}
        onDiscard={discardOutgoing}
      />
      {room &&
        (room.blocked_by ? (
          <Blocked room={room} />
        ) : (
          <MessageField
            roomId={roomId}
            name={roomName(room)}
            working={working}
            onStopWorking={stopWorking}
            onSend={sendDraft}
          />
        ))}
      {asked?.action === 'react' && (
        <Modal title="React" width={380} onClose={close}>
          <div style={{ padding: '4px 12px' }}>
            <EmojiPanel
              onEmoji={(emoji) => {
                react(asked.message, emoji);
                close();
              }}
            />
          </div>
        </Modal>
      )}
      {asked?.action === 'delete' && (
        <Ask
          danger
          title="Delete this message?"
          text="It goes away for everyone in this conversation. You cannot undo this."
          ok="Delete message"
          onOk={() => {
            remove.mutate(asked.message.chat_id);
            if (working?.message.chat_id === asked.message.chat_id) stopWorking();
            close();
          }}
          onClose={close}
        />
      )}
    </div>
  );
}

function Blocked({ room }: { room: ChatRoom }) {
  const { act, isPending } = useAccountAction(room.other_user?.user_id ?? 0, room.other_user?.username ?? '');
  return (
    <div className="message-field is-blocked">
      {room.blocked_by === 'you' ? (
        <>
          <p>You blocked this account. You cannot message each other.</p>
          <button
            type="button"
            className="button is-small"
            disabled={isPending}
            onClick={() => act({ kind: 'block', on: false })}
          >
            Unblock
          </button>
        </>
      ) : (
        <p>You cannot message this account.</p>
      )}
    </div>
  );
}
