import { create } from 'zustand';
import type { OutgoingMessage } from '@/lib/services/chat';

interface ChatState {
  /** The room on screen. */
  activeRoomId: number | null;
  setActiveRoomId: (id: number | null) => void;
  typingByRoom: Record<number, number[]>;
  setTyping: (roomId: number, userId: number, typing: boolean) => void;
  /** Messages on their way and messages that failed, newest first. */
  outgoing: OutgoingMessage[];
  setOutgoing: (change: (all: OutgoingMessage[]) => OutgoingMessage[]) => void;
}

export const useChatStore = create<ChatState>((set) => ({
  activeRoomId: null,
  setActiveRoomId: (id) => set({ activeRoomId: id }),
  typingByRoom: {},
  setTyping: (roomId, userId, typing) =>
    set((s) => {
      const now = s.typingByRoom[roomId] ?? [];
      if (now.includes(userId) === typing) return s;
      const next = typing ? [...now, userId] : now.filter((id) => id !== userId);
      return { typingByRoom: { ...s.typingByRoom, [roomId]: next } };
    }),
  outgoing: [],
  setOutgoing: (change) => set((s) => ({ outgoing: change(s.outgoing) })),
}));
