'use client';

import { useEffect } from 'react';
import { useQueryClient, type InfiniteData, type QueryClient } from '@tanstack/react-query';
import { receivedKey, requestedKey } from '@/hooks/useFollowRequests';
import { openLiveSocket, type LiveEvent } from '@/lib/liveSocket';
import type { ChatMessage, ChatRoom } from '@/lib/services/chat';
import type { NotificationItem, PaginatedNotificationResponse } from '@/lib/services/notifications';
import { useAuthStore } from '@/stores/authStore';
import { useChatStore } from '@/stores/chatStore';
import { useNotificationStore } from '@/stores/notificationStore';
import {
  addMessage,
  getMessages,
  messagesKey,
  roomsKey,
  setReadUpTo,
  setRoomUnread,
  unreadKey,
  updateMessage,
  updateRooms,
  withReaction,
  withoutReaction,
} from './chat/chatCache';

interface RoomEvent {
  room_id: number;
}

interface MessageEvent extends RoomEvent {
  chat_id: number;
}

interface ReactionEvent extends MessageEvent {
  user_id: number;
  emoji: string;
}

interface NotificationEvent {
  Notification: { ID: number; Type: string; Message: string; ReferenceID: number | null; CreatedAt: string };
  Actor: NotificationItem['actor'];
}

/** Opens the one live connection of the app. Mount it once. */
export function useLiveEvents() {
  const queryClient = useQueryClient();
  const userId = useAuthStore((s) => s.user?.id);
  const signedIn = useAuthStore((s) => !!s.token);

  useEffect(() => {
    if (!signedIn || !userId) return;
    return openLiveSocket(
      (event) => handle(queryClient, userId, event),
      () => {
        void queryClient.invalidateQueries({ queryKey: ['chat'] });
        void queryClient.invalidateQueries({ queryKey: ['notifications'] });
      }
    );
  }, [queryClient, signedIn, userId]);
}

function handle(queryClient: QueryClient, userId: number, { event, data }: LiveEvent) {
  const chat = useChatStore.getState();
  switch (event) {
    case 'message:new':
      return newMessage(queryClient, userId, data as ChatMessage);

    case 'message:edited': {
      const { room_id, chat_id, message } = data as MessageEvent & { message: string };
      return updateMessage(queryClient, room_id, chat_id, (m) => ({ ...m, message, is_edited: true }));
    }

    case 'message:deleted': {
      const { room_id, chat_id } = data as MessageEvent;
      const deleted_at = new Date().toISOString();
      return updateMessage(queryClient, room_id, chat_id, (m) => ({ ...m, deleted_at }));
    }

    case 'message:read': {
      const { room_id, read_by, read_up_to } = data as RoomEvent & { read_by: number; read_up_to: number };
      setReadUpTo(queryClient, room_id, read_up_to);
      if (read_by === userId) setRoomUnread(queryClient, room_id, false); // maybe on another device
      return;
    }

    case 'message:reaction:added': {
      const { room_id, chat_id, emoji, user_id } = data as ReactionEvent;
      return updateMessage(queryClient, room_id, chat_id, (m) => withReaction(m, emoji, user_id));
    }

    case 'message:reaction:removed': {
      const { room_id, chat_id, emoji, user_id } = data as ReactionEvent;
      return updateMessage(queryClient, room_id, chat_id, (m) => withoutReaction(m, emoji, user_id));
    }

    case 'typing:start':
    case 'typing:stop': {
      const { room_id, user_id } = data as RoomEvent & { user_id: number };
      return chat.setTyping(room_id, user_id, event === 'typing:start');
    }

    case 'room:changed': {
      const { room_id } = data as RoomEvent;
      const changed = [['chat', 'rooms'], ['chat', 'room', room_id], messagesKey(room_id), unreadKey];
      changed.forEach((queryKey) => void queryClient.invalidateQueries({ queryKey }));
      return;
    }

    case 'room:removed': {
      const { room_id } = data as RoomEvent;
      if (chat.activeRoomId === room_id) chat.setActiveRoomId(null);
      setRoomUnread(queryClient, room_id, false);
      return updateRooms(queryClient, (rooms) => rooms.filter((r) => r.room_id !== room_id));
    }

    case 'user:profile_updated': {
      const { user_id, avatar_url } = data as { user_id: number; avatar_url: string };
      updateRooms(queryClient, (rooms) =>
        rooms.map((r) =>
          r.other_user?.user_id === user_id ? { ...r, other_user: { ...r.other_user, avatar_url } } : r
        )
      );
      return void queryClient.invalidateQueries({ queryKey: ['profile', user_id] });
    }

    case 'notification:new':
      return newNotification(queryClient, data as NotificationEvent);
  }
}

function newMessage(queryClient: QueryClient, userId: number, message: ChatMessage) {
  const { activeRoomId, setTyping } = useChatStore.getState();
  const own = message.sender.id === userId;
  // While this tab is sending, the answer to the request puts the message in place.
  const sending = own && getMessages(queryClient, message.room_id).some((m) => m.chat_id < 0);
  if (!sending) addMessage(queryClient, message);
  setTyping(message.room_id, message.sender.id, false);

  const unread = !own && message.room_id !== activeRoomId;
  if (unread) setRoomUnread(queryClient, message.room_id, true);

  updateRooms(queryClient, (rooms) => {
    const room = rooms.find((r) => r.room_id === message.room_id);
    if (!room) {
      void queryClient.invalidateQueries({ queryKey: roomsKey });
      return rooms;
    }
    const changed: ChatRoom = {
      ...room,
      updated_at: message.created_at,
      last_message: {
        chat_id: message.chat_id,
        sender_id: message.sender.id,
        message: message.message,
        gif_url: message.gif_url ?? null,
        has_media: message.media.length > 0,
        created_at: message.created_at,
      },
      unread_count: room.unread_count + (unread ? 1 : 0),
    };
    return [changed, ...rooms.filter((r) => r !== room)];
  });
}

function newNotification(queryClient: QueryClient, { Notification: n, Actor: actor }: NotificationEvent) {
  const item: NotificationItem = {
    id: n.ID,
    type: n.Type,
    message: n.Message,
    reference_id: n.ReferenceID ?? null,
    created_at: n.CreatedAt,
    actor,
  };
  queryClient.setQueryData<InfiniteData<PaginatedNotificationResponse>>(['notifications'], (old) => {
    if (!old?.pages[0] || old.pages[0].data.some((other) => other.id === item.id)) return old;
    const [first, ...rest] = old.pages;
    return { ...old, pages: [{ ...first, data: [item, ...first.data] }, ...rest] };
  });
  if (n.Type === 'follow_request') void queryClient.invalidateQueries({ queryKey: receivedKey });
  if (n.Type === 'follow_accepted') {
    void queryClient.invalidateQueries({ queryKey: requestedKey });
    void queryClient.invalidateQueries({ queryKey: ['profile', actor.user_id] });
    queryClient.removeQueries({ queryKey: ['threads', actor.user_id] });
  }
  useNotificationStore.getState().increment();
}
