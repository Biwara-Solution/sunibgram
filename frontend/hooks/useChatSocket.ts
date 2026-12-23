'use client';

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import {
  useWebSocket,
  type ServerEnvelope,
  type SocketErrorPayload,
  type WebSocketStatus,
  type ClientEnvelope,
} from './useWebSocket';
import type { ChatMessage, ChatReactionSummary, ChatRoom } from '@/lib/services/chat';
import {
  addMessage,
  getMessages,
  roomsKey,
  setReadUpTo,
  updateMessage,
  updateRoom,
  updateRooms,
  withReaction,
  withoutReaction,
} from './chat/chatCache';

// ── Payload types matching actual backend broadcasts ──────────────────────────

interface TypingPayload {
  room_id: number;
  user_id: number;
}

interface MessageEditedPayload {
  chat_id: number;
  room_id: number;
  sender_id: number;
  message: string;
  is_edited: boolean;
}

interface MessageDeletedPayload {
  chat_id: number;
  room_id: number;
  sender_id: number;
  deleted_by: number;
}

interface MessageReadPayload {
  room_id: number;
  read_by: number;
  read_up_to: number;
}

interface MessageReactionPayload {
  chat_id: number;
  room_id: number;
  user_id: number;
  emoji: string;
}

interface UserProfileUpdatedPayload {
  user_id: number;
  avatar_url: string;
}

// ── Client → server message shapes ───────────────────────────────────────────

interface JoinRoomMessage extends ClientEnvelope {
  event: 'join_room';
  room_id: number;
}

interface LeaveRoomMessage extends ClientEnvelope {
  event: 'leave_room';
  room_id: number;
}

interface TypingStartMessage extends ClientEnvelope {
  event: 'typing:start';
  room_id: number;
}

interface TypingStopMessage extends ClientEnvelope {
  event: 'typing:stop';
  room_id: number;
}

// ── Hook interface ────────────────────────────────────────────────────────────

export interface UseChatSocketOptions {
  accessToken: string | null;
  currentUserId?: number;
  activeRoomId?: number | null;
  onSocketError?: (payload: SocketErrorPayload) => void;
}

export interface UseChatSocketResult {
  status: WebSocketStatus;
  lastError: string | null;
  typingUsersByRoom: Record<number, number[]>;
  joinRoom: (roomId: number) => boolean;
  leaveRoom: (roomId: number) => boolean;
  startTyping: (roomId: number) => boolean;
  stopTyping: (roomId: number) => boolean;
}

// ── Typing state helpers ──────────────────────────────────────────────────────

function addTypingUser(
  current: Record<number, number[]>,
  payload: TypingPayload,
): Record<number, number[]> {
  const existing = current[payload.room_id] ?? [];
  if (existing.includes(payload.user_id)) return current;
  return { ...current, [payload.room_id]: [...existing, payload.user_id] };
}

function removeTypingUser(
  current: Record<number, number[]>,
  payload: TypingPayload,
): Record<number, number[]> {
  const existing = current[payload.room_id] ?? [];
  return {
    ...current,
    [payload.room_id]: existing.filter((id) => id !== payload.user_id),
  };
}

// ── Hook ──────────────────────────────────────────────────────────────────────

export function useChatSocket({
  accessToken,
  currentUserId,
  activeRoomId,
  onSocketError,
}: UseChatSocketOptions): UseChatSocketResult {
  const queryClient = useQueryClient();
  const [typingUsersByRoom, setTypingUsersByRoom] = useState<Record<number, number[]>>({});

  // Ref so we can call sendJson from inside handleMessage without a circular dep
  const sendJsonRef = useRef<((msg: ClientEnvelope) => boolean) | null>(null);

  const handleMessage = useCallback(
    (message: ServerEnvelope): void => {
      switch (message.event) {
        // ── New message ────────────────────────────────────────────────────
        case 'message:new': {
          const raw = message.data as Record<string, unknown>;
          const msg: ChatMessage = {
            chat_id: raw.chat_id as number,
            room_id: raw.room_id as number,
            sender: raw.sender as ChatMessage['sender'],
            reply_to: raw.reply_to
              ? (raw.reply_to as ChatMessage['reply_to'])
              : undefined,
            message: (raw.message as string | undefined) ?? null,
            gif_url: (raw.gif_url as string | null | undefined) ?? null,
            media: (raw.media as ChatMessage['media']) ?? [],
            reactions: (raw.reactions as ChatReactionSummary[]) ?? [],
            deleted_at: (raw.deleted_at as string | undefined) ?? null,
            created_at: raw.created_at as string,
          };

          const own = msg.sender.id === currentUserId;
          // While this tab is sending, the answer to the request puts the message in place.
          const sending = own && getMessages(queryClient, msg.room_id).some((m) => m.chat_id < 0);
          if (!sending) addMessage(queryClient, msg);

          updateRooms(queryClient, (rooms) => {
            const room = rooms.find((r) => r.room_id === msg.room_id);
            if (!room) {
              void queryClient.invalidateQueries({ queryKey: roomsKey });
              return rooms;
            }
            const unread = !own && msg.room_id !== activeRoomId;
            const changed: ChatRoom = {
              ...room,
              updated_at: msg.created_at,
              last_message: {
                chat_id: msg.chat_id,
                sender_id: msg.sender.id,
                message: msg.message,
                gif_url: msg.gif_url ?? null,
                has_media: msg.media.length > 0,
                created_at: msg.created_at,
              },
              unread_count: room.unread_count + (unread ? 1 : 0),
            };
            return [changed, ...rooms.filter((r) => r !== room)];
          });
          break;
        }

        // ── New room (created by someone else or first DM) ─────────────────
        case 'room:new': {
          const room = message.data as ChatRoom;
          updateRooms(queryClient, (rooms) =>
            rooms.some((r) => r.room_id === room.room_id) ? rooms : [room, ...rooms],
          );
          // Auto-join the socket room so we receive future broadcasts for it
          sendJsonRef.current?.({ event: 'join_room', room_id: room.room_id } as ClientEnvelope);
          break;
        }

        // ── Avatar / profile updated ───────────────────────────────────────
        case 'user:profile_updated': {
          const payload = message.data as UserProfileUpdatedPayload;
          // Update avatar in all rooms where the updated user is the other participant
          updateRooms(queryClient, (rooms) =>
            rooms.map((r) =>
              r.other_user?.user_id === payload.user_id
                ? { ...r, other_user: { ...r.other_user, avatar_url: payload.avatar_url } }
                : r,
            ),
          );
          // Also invalidate the profile cache so ChatHeader and other components update
          void queryClient.invalidateQueries({ queryKey: ['profile', payload.user_id] });
          break;
        }

        // ── Message edited ────────────────────────────────────────────────
        case 'message:edited': {
          const payload = message.data as MessageEditedPayload;
          updateMessage(queryClient, payload.room_id, payload.chat_id, (m) => ({
            ...m,
            message: payload.message,
            is_edited: true,
          }));
          break;
        }

        // ── Message deleted ───────────────────────────────────────────────
        case 'message:deleted': {
          const payload = message.data as MessageDeletedPayload;
          updateMessage(queryClient, payload.room_id, payload.chat_id, (m) => ({
            ...m,
            deleted_at: new Date().toISOString(),
          }));
          break;
        }

        // ── Read receipts ─────────────────────────────────────────────────
        case 'message:read': {
          const payload = message.data as MessageReadPayload;
          setReadUpTo(queryClient, payload.room_id, payload.read_up_to);
          // Read on another device.
          if (payload.read_by === currentUserId) {
            updateRoom(queryClient, payload.room_id, (room) => ({ ...room, unread_count: 0 }));
          }
          break;
        }

        // ── Reaction added ────────────────────────────────────────────────
        case 'message:reaction:added': {
          const payload = message.data as MessageReactionPayload;
          updateMessage(queryClient, payload.room_id, payload.chat_id, (m) =>
            withReaction(m, payload.emoji, payload.user_id),
          );
          break;
        }

        // ── Reaction removed ──────────────────────────────────────────────
        case 'message:reaction:removed': {
          const payload = message.data as MessageReactionPayload;
          updateMessage(queryClient, payload.room_id, payload.chat_id, (m) =>
            withoutReaction(m, payload.emoji, payload.user_id),
          );
          break;
        }

        // ── Typing indicators ─────────────────────────────────────────────
        case 'typing:start': {
          const payload = message.data as TypingPayload;
          if (payload.user_id === currentUserId) break;
          setTypingUsersByRoom((curr) => addTypingUser(curr, payload));
          break;
        }

        case 'typing:stop': {
          const payload = message.data as TypingPayload;
          setTypingUsersByRoom((curr) => removeTypingUser(curr, payload));
          break;
        }
      }
    },
    [queryClient, currentUserId, activeRoomId],
  );

  const socket = useWebSocket({
    accessToken,
    onMessage: handleMessage,
    onErrorMessage: onSocketError,
  });

  // Keep ref in sync so handleMessage can emit join_room for room:new events
  useEffect(() => {
    sendJsonRef.current = socket.sendJson;
  }, [socket.sendJson]);

  // Messages sent while the connection was down are only in the database.
  const openedBefore = useRef(false);
  useEffect(() => {
    if (socket.status !== 'open') return;
    if (openedBefore.current) void queryClient.invalidateQueries({ queryKey: ['chat'] });
    openedBefore.current = true;
  }, [socket.status, queryClient]);

  const joinRoom = useCallback(
    (roomId: number): boolean =>
      socket.sendJson<JoinRoomMessage>({ event: 'join_room', room_id: roomId }),
    [socket],
  );

  const leaveRoom = useCallback(
    (roomId: number): boolean =>
      socket.sendJson<LeaveRoomMessage>({ event: 'leave_room', room_id: roomId }),
    [socket],
  );

  const startTyping = useCallback(
    (roomId: number): boolean =>
      socket.sendJson<TypingStartMessage>({ event: 'typing:start', room_id: roomId }),
    [socket],
  );

  const stopTyping = useCallback(
    (roomId: number): boolean =>
      socket.sendJson<TypingStopMessage>({ event: 'typing:stop', room_id: roomId }),
    [socket],
  );

  return useMemo(
    () => ({
      status: socket.status,
      lastError: socket.lastError,
      typingUsersByRoom,
      joinRoom,
      leaveRoom,
      startTyping,
      stopTyping,
    }),
    [joinRoom, leaveRoom, socket.lastError, socket.status, startTyping, stopTyping, typingUsersByRoom],
  );
}
