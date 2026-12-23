import { create } from 'zustand';

interface ChatState {
  /** The room on screen. */
  activeRoomId: number | null;
  setActiveRoomId: (id: number | null) => void;
  typingByRoom: Record<number, number[]>;
  setTyping: (roomId: number, userId: number, typing: boolean) => void;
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
}));
