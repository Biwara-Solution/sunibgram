import type { ChatMessage } from '#lib/features/messages/room.ts';

/** What the reader is doing with an earlier message. */
export type Working = { on: 'reply' | 'edit'; message: ChatMessage };
