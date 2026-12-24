import { create } from 'zustand';
import type { OutgoingMessage } from '@/lib/services/chat';

interface ChatState {
  /** The room on screen. */
  activeRoomId: number | null;
  setActiveRoomId: (id: number | null) => void;
  typingByRoom: Record<number, number[]>;
  setTyping: (roomId: number, userId: number, typing: boolean) => void;
  clearTyping: () => void;
  /** Messages on their way and messages that failed, newest first. */
  outgoing: OutgoingMessage[];
  setOutgoing: (change: (all: OutgoingMessage[]) => OutgoingMessage[]) => void;
}

/** The stop event is lost when the other one closes the app, so "Typing" also ends by itself. */
const TYPING_MS = 6000;
const typingEnds = new Map<string, ReturnType<typeof setTimeout>>();

export const useChatStore = create<ChatState>((set, get) => ({
  activeRoomId: null,
  setActiveRoomId: (id) => set({ activeRoomId: id }),
  typingByRoom: {},
  setTyping: (roomId, userId, typing) => {
    const key = `${roomId}:${userId}`;
    clearTimeout(typingEnds.get(key));
    if (typing) typingEnds.set(key, setTimeout(() => get().setTyping(roomId, userId, false), TYPING_MS));
    set((s) => {
      const now = s.typingByRoom[roomId] ?? [];
      if (now.includes(userId) === typing) return s;
      const next = typing ? [...now, userId] : now.filter((id) => id !== userId);
      return { typingByRoom: { ...s.typingByRoom, [roomId]: next } };
    });
  },
  clearTyping: () => set({ typingByRoom: {} }),
  outgoing: [],
  setOutgoing: (change) => set((s) => ({ outgoing: change(s.outgoing) })),
}));
