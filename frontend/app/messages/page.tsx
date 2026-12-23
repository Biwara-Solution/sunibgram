'use client';

import { Suspense, useCallback, useEffect, useMemo, useState } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { MessageCircle } from 'lucide-react';
import { ConversationList } from '@/components/chat/ConversationList';
import { ChatHeader } from '@/components/chat/ChatHeader';
import { MessageList } from '@/components/chat/MessageList';
import { ChatInput } from '@/components/chat/ChatInput';
import { NewChatModal } from '@/components/chat/NewChatModal';
import { GroupSettingsModal } from '@/components/chat/GroupSettingsModal';
import { useChatMessages } from '@/hooks/chat/useChatMessages';
import { useChatRoom } from '@/hooks/chat/useChatRooms';
import { useMarkRead } from '@/hooks/chat/useMarkRead';
import { setRoomUnread } from '@/hooks/chat/chatCache';
import { useProfile } from '@/hooks/useProfile';
import { useChatStore } from '@/stores/chatStore';
import { useAuthStore } from '@/stores/authStore';
import { useDeleteMessage } from '@/hooks/chat/useDeleteMessage';
import { useAddReaction, useRemoveReaction, useSwapReaction } from '@/hooks/chat/useReactToMessage';
import { useSearchParams } from 'next/navigation';
import { sendTyping } from '@/lib/liveSocket';
import type { ChatMessage } from '@/lib/services/chat';

function RoomDeepLink({ onSelectRoom }: { onSelectRoom: (id: number | null) => void }) {
  const searchParams = useSearchParams();
  useEffect(() => {
    const roomParam = searchParams.get('room');
    if (roomParam) onSelectRoom(Number(roomParam));
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return null;
}

export default function MessagesPage() {
  const user = useAuthStore((s) => s.user);
  const queryClient = useQueryClient();
  const { activeRoomId, setActiveRoomId, typingByRoom } = useChatStore();
  const [showNewChat, setShowNewChat] = useState(false);
  const [showGroupSettings, setShowGroupSettings] = useState(false);
  const [editingMessage, setEditingMessage] = useState<ChatMessage | null>(null);
  const [replyingTo, setReplyingTo] = useState<ChatMessage | null>(null);

  const deleteMessage = useDeleteMessage(activeRoomId ?? 0);
  const addReaction = useAddReaction(activeRoomId ?? 0);
  const removeReaction = useRemoveReaction(activeRoomId ?? 0);
  const swapReaction = useSwapReaction(activeRoomId ?? 0);

  const handleEditMessage = useCallback((message: ChatMessage) => {
    setEditingMessage(message);
  }, []);

  const handleDeleteMessage = useCallback((chatId: number) => {
    deleteMessage.mutate(chatId);
  }, [deleteMessage]);

  const handleCancelEdit = useCallback(() => {
    setEditingMessage(null);
  }, []);

  const handleReplyMessage = useCallback((message: ChatMessage) => {
    setReplyingTo(message);
    setEditingMessage(null);
  }, []);

  const handleCancelReply = useCallback(() => {
    setReplyingTo(null);
  }, []);

  const handleReact = useCallback((chatId: number, emoji: string) => {
    addReaction.mutate({ chatId, emoji });
  }, [addReaction]);

  // Single entry point for switching rooms. Resets edit/reply drafts in the
  // same call so we don't have to schedule extra setState inside an effect.
  const handleSelectRoom = useCallback((id: number | null) => {
    setEditingMessage(null);
    setReplyingTo(null);
    setActiveRoomId(id);
  }, [setActiveRoomId]);

  const handleUnreact = useCallback((chatId: number, emoji: string) => {
    removeReaction.mutate({ chatId, emoji });
  }, [removeReaction]);

  const handleSwapReact = useCallback((chatId: number, oldEmoji: string, newEmoji: string) => {
    swapReaction.mutate({ chatId, oldEmoji, newEmoji });
  }, [swapReaction]);

  const messagesQuery = useChatMessages(activeRoomId);
  const activeRoom = useChatRoom(activeRoomId);
  const messages = useMemo(() => messagesQuery.data?.pages.flatMap((page) => page.data) ?? [], [messagesQuery.data]);
  const { mutate: markRead } = useMarkRead();

  // For private rooms, fetch the other person's full profile (avatar, name, faculty)
  const otherUserId = activeRoom?.type === 'private' ? activeRoom.other_user?.user_id : undefined;
  const { data: otherProfile } = useProfile(otherUserId ?? null);

  useEffect(() => {
    if (activeRoomId) setRoomUnread(queryClient, activeRoomId, false);
  }, [activeRoomId, queryClient]);
  // Away from this page no room is open, so new messages count as unread again.
  useEffect(() => () => setActiveRoomId(null), [setActiveRoomId]);

  const newestFromOthers = messages.find((m) => m.sender.id !== user?.id && m.chat_id > 0)?.chat_id;
  useEffect(() => {
    if (activeRoomId && newestFromOthers) markRead({ roomId: activeRoomId, chatId: newestFromOthers });
  }, [activeRoomId, newestFromOthers, markRead]);

  // Whether anyone else is currently typing in this room
  const isTyping = useMemo(() => {
    if (!activeRoomId || !user) return false;
    const typingIds = typingByRoom[activeRoomId] ?? [];
    return typingIds.some((id) => id !== user.id);
  }, [typingByRoom, activeRoomId, user]);

  // Typing user display names — used by MessageList for the bubble label (if any)
  const typingUserNames = useMemo(() => {
    if (!activeRoomId) return [];
    const typingIds = typingByRoom[activeRoomId] ?? [];
    if (typingIds.length === 0) return [];
    const nameMap = new Map<number, string>();
    messages.forEach((m) => nameMap.set(m.sender.id, m.sender.username));
    return typingIds.map((uid) => nameMap.get(uid) ?? `User ${uid}`);
  }, [typingByRoom, activeRoomId, messages]);

  return (
    <div
      className={`messages-shell${activeRoomId ? ' has-active-room' : ''}`}
      style={{
        display: 'flex',
        height: '100vh',
        overflow: 'hidden',
      }}
    >
      <Suspense fallback={null}>
        <RoomDeepLink onSelectRoom={handleSelectRoom} />
      </Suspense>

      {/* Left — Conversation list */}
      <div className="messages-list-pane" style={{ width: 300, flexShrink: 0 }}>
        <ConversationList
          activeRoomId={activeRoomId}
          onRoomSelect={handleSelectRoom}
          onNewChat={() => setShowNewChat(true)}
          typingUsersByRoom={typingByRoom}
        />
      </div>

      {/* Right — Active conversation */}
      <div
        className="messages-chat-pane"
        style={{
          flex: 1,
          display: 'flex',
          flexDirection: 'column',
          overflow: 'hidden',
          minWidth: 0,
        }}
      >
        {activeRoom ? (
          <>
            <ChatHeader
              room={activeRoom}
              otherProfile={otherProfile}
              isTyping={isTyping}
              onBack={() => handleSelectRoom(null)}
              onGroupSettings={
                activeRoom.type === 'group'
                  ? () => setShowGroupSettings(true)
                  : undefined
              }
            />
            <MessageList
              messages={messages}
              currentUserId={user?.id ?? 0}
              isLoading={messagesQuery.isLoading}
              key={activeRoomId}
              readUpTo={messagesQuery.data?.pages[0]?.meta.read_up_to ?? 0}
              hasOlder={messagesQuery.hasNextPage}
              isLoadingOlder={messagesQuery.isFetchingNextPage}
              onLoadOlder={messagesQuery.fetchNextPage}
              typingUsers={typingUserNames}
              isPrivateRoom={activeRoom.type === 'private'}
              onEditMessage={handleEditMessage}
              onDeleteMessage={handleDeleteMessage}
              onReplyMessage={handleReplyMessage}
              onReact={handleReact}
              onUnreact={handleUnreact}
              onSwapReact={handleSwapReact}
            />
            <ChatInput
              roomId={activeRoomId!}
              editingMessage={editingMessage}
              onCancelEdit={handleCancelEdit}
              replyingTo={replyingTo}
              onCancelReply={handleCancelReply}
              onStartTyping={(roomId) => sendTyping(roomId, true)}
              onStopTyping={(roomId) => sendTyping(roomId, false)}
            />
          </>
        ) : (
          <div
            style={{
              flex: 1,
              display: 'flex',
              flexDirection: 'column',
              alignItems: 'center',
              justifyContent: 'center',
              gap: 16,
            }}
          >
            <div
              style={{
                width: 72,
                height: 72,
                borderRadius: '50%',
                background: 'var(--bg)',
                border: '1px solid var(--border)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
              }}
            >
              <MessageCircle size={36} strokeWidth={1.4} style={{ color: 'var(--text)' }} />
            </div>
            <div style={{ textAlign: 'center', display: 'flex', flexDirection: 'column', gap: 6 }}>
              <div style={{ fontSize: 20, fontWeight: 700, color: 'var(--text)', letterSpacing: '-0.02em' }}>
                Start a Conversation
              </div>
              <div style={{ fontSize: 14, color: 'var(--text-muted)', maxWidth: 280 }}>
                Choose from your existing conversations, or start a new one.
              </div>
            </div>
            <button
              onClick={() => setShowNewChat(true)}
              className="btn-solid"
              style={{
                padding: '10px 24px',
                borderRadius: 9999,
                background: 'var(--text)',
                color: 'var(--bg)',
                border: 'none',
                cursor: 'pointer',
                fontWeight: 700,
                fontSize: 14,
                fontFamily: 'inherit',
              }}
            >
              New chat
            </button>
          </div>
        )}
      </div>
      {showNewChat && (
        <NewChatModal
          onClose={() => setShowNewChat(false)}
          onRoomCreated={(roomId) => {
            setShowNewChat(false);
            handleSelectRoom(roomId);
          }}
        />
      )}
      {showGroupSettings && activeRoom?.type === 'group' && (
        <GroupSettingsModal
          room={activeRoom}
          onClose={() => setShowGroupSettings(false)}
          onLeave={() => {
            setShowGroupSettings(false);
            handleSelectRoom(null);
          }}
        />
      )}
    </div>
  );
}
