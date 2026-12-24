import { useQueryClient, type QueryClient } from '@tanstack/svelte-query';
import {
  addMessage,
  emptyMessage,
  messagesKey,
  roomKey,
  roomsKey,
  setReadUpTo,
  setRoomUnread,
  unreadKey,
  updateMessage,
  updateRoom,
  updateRooms,
  withReaction,
  withoutReaction,
} from '#lib/features/messages/chatCache.ts';
import { openLiveSocket, type LiveEvent } from '#lib/platform/live/liveSocket.ts';
import type { ChatMessage, ChatRoom } from '#lib/features/messages/room.ts';
import type { ActivityType } from '#lib/features/activity/list-activity/notifications.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import { chat } from '#lib/features/messages/chat.svelte.ts';
import { activityChanged } from '#lib/features/activity/list-activity/useActivity.svelte.ts';
import { requestedKey } from '#lib/features/people/follow/useFollowRequests.svelte.ts';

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
  type: ActivityType;
  actor_id: number;
}

/** Opens the one live connection of the app. Mount it once. */
export function useLiveEvents() {
  const queryClient = useQueryClient();
  const userId = $derived(auth.user?.id);
  // A new token every hour must not open the connection again.
  const signedIn = $derived(!!auth.token);
  $effect(() => {
    if (!signedIn || !userId) return;
    const me = userId;
    return openLiveSocket(
      (event) => handle(queryClient, me, event),
      () => {
        chat.typing.clear();
        void queryClient.invalidateQueries({ queryKey: ['chat'] });
        activityChanged(queryClient);
      },
    );
  });
}

function handle(queryClient: QueryClient, userId: number, { event, data }: LiveEvent) {
  switch (event) {
    case 'message:new':
      return newMessage(queryClient, userId, data as ChatMessage);

    case 'message:edited': {
      const { room_id, chat_id, message } = data as MessageEvent & { message: string };
      updateRoom(queryClient, room_id, (room) =>
        room.last_message?.chat_id === chat_id ? { ...room, last_message: { ...room.last_message, message } } : room,
      );
      return updateMessage(queryClient, room_id, chat_id, (m) => ({ ...m, message, is_edited: true }));
    }

    case 'message:deleted': {
      const { room_id, chat_id } = data as MessageEvent;
      emptyMessage(queryClient, room_id, chat_id);
      // The list shows the newest message, and that may be this one.
      return void queryClient.invalidateQueries({ queryKey: roomsKey });
    }

    case 'message:read': {
      const { room_id, read_by, read_up_to, read_at } = data as RoomEvent & {
        read_by: number;
        read_up_to: number;
        read_at: string;
      };
      setReadUpTo(queryClient, room_id, read_up_to, read_by === userId ? undefined : read_at);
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
      const changed = [['chat', 'rooms'], roomKey(room_id), messagesKey(room_id), unreadKey];
      changed.forEach((queryKey) => void queryClient.invalidateQueries({ queryKey }));
      return;
    }

    case 'room:removed': {
      const { room_id } = data as RoomEvent;
      setRoomUnread(queryClient, room_id, false);
      updateRooms(queryClient, (rooms) => rooms.filter((r) => r.room_id !== room_id));
      // An open conversation asks for its room again and then says that it is gone.
      queryClient.removeQueries({ queryKey: messagesKey(room_id) });
      return void queryClient.resetQueries({ queryKey: roomKey(room_id) });
    }

    case 'user:profile_updated': {
      const { user_id, avatar_url } = data as { user_id: number; avatar_url: string };
      updateRooms(queryClient, (rooms) =>
        rooms.map((r) =>
          r.other_user?.user_id === user_id ? { ...r, other_user: { ...r.other_user, avatar_url } } : r,
        ),
      );
      return void queryClient.invalidateQueries({ queryKey: ['profile', user_id] });
    }

    case 'notification:new':
      return newNotification(queryClient, data as NotificationEvent);
  }
}

function newMessage(queryClient: QueryClient, userId: number, message: ChatMessage) {
  const { activeRoomId, outgoing } = chat;
  const own = message.sender.id === userId;
  // While this tab is sending, the answer to the request puts the message in place.
  const sending = own && outgoing.some((m) => m.room_id === message.room_id && !m.problem);
  if (!sending) addMessage(queryClient, message);
  chat.setTyping(message.room_id, message.sender.id, false);

  const unread = !own && (message.room_id !== activeRoomId || document.hidden);
  if (unread) setRoomUnread(queryClient, message.room_id, true);

  updateRooms(queryClient, (rooms) => {
    const room = rooms.find((r) => r.room_id === message.room_id);
    if (!room) {
      void queryClient.invalidateQueries({ queryKey: roomsKey });
      return rooms;
    }
    const count = room.unread_count + (unread ? 1 : 0);
    // One that arrives late does not take the place of the newer last message.
    if (room.last_message && room.last_message.chat_id > message.chat_id) {
      return rooms.map((r) => (r === room ? { ...room, unread_count: count } : r));
    }
    const changed: ChatRoom = {
      ...room,
      updated_at: message.created_at,
      last_message: {
        chat_id: message.chat_id,
        sender_id: message.sender.id,
        sender_username: message.sender.username,
        message: message.message,
        gif_url: message.gif_url ?? null,
        media_type: message.media[0]?.media_type,
        shared_post: !!message.shared_thread,
        created_at: message.created_at,
      },
      unread_count: count,
    };
    return [changed, ...rooms.filter((r) => r !== room)];
  });
}

function newNotification(queryClient: QueryClient, { type, actor_id }: NotificationEvent) {
  activityChanged(queryClient);
  if (type === 'follow_accepted') {
    void queryClient.invalidateQueries({ queryKey: requestedKey });
    void queryClient.invalidateQueries({ queryKey: ['profile', actor_id] });
    queryClient.removeQueries({ queryKey: ['threads', actor_id] });
  }
  if (type === 'community_accepted') void queryClient.invalidateQueries({ queryKey: ['community'] });
}
