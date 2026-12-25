import { SvelteMap } from 'svelte/reactivity';
import type { OutgoingMessage } from '#lib/features/messages/send-message/api.ts';

/** The stop event is lost when the other one closes the app, so "Typing" also ends by itself. */
const TYPING_MS = 6000;
const typingEnds = new Map<string, ReturnType<typeof setTimeout>>();

class Chat {
  /** The room on screen. */
  activeRoomId = $state<number | null>(null);
  /** The people who type, by room. */
  typing = new SvelteMap<number, number[]>();
  /** Messages on their way and messages that failed, newest first. */
  outgoing = $state.raw<OutgoingMessage[]>([]);

  /** The next person on this computer sees nothing of this one. */
  clear() {
    this.typing.clear();
    this.outgoing = [];
  }

  setTyping(roomId: number, userId: number, typing: boolean) {
    const key = `${roomId}:${userId}`;
    clearTimeout(typingEnds.get(key));
    if (typing) typingEnds.set(key, setTimeout(() => this.setTyping(roomId, userId, false), TYPING_MS));
    const now = this.typing.get(roomId) ?? [];
    if (now.includes(userId) !== typing) this.typing.set(roomId, typing ? [...now, userId] : now.filter((id) => id !== userId));
  }
}

export const chat = new Chat();
