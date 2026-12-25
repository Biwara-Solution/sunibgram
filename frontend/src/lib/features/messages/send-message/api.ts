import type { ChatMessage } from '#lib/features/messages/room.ts';
import { api } from '#lib/platform/api/api.ts';

/** A message that the server does not have yet. Its chat_id is below zero. */
export interface OutgoingMessage extends ChatMessage {
  files: File[];
  /** Stays the same when it is sent again, so it never arrives twice. */
  key?: string;
  /** Why it was not sent. */
  problem?: string;
}

/** The message is saved, but the server could not read it back. */
interface SentUnread {
  chat_id: number;
  room_id: number;
}

export async function sendMessage(
  roomId: number,
  message: string | null,
  files: File[],
  token: string,
  gifUrl?: string | null,
  replyToId?: number | null,
  key?: string,
): Promise<ChatMessage | SentUnread> {
  const form = new FormData();
  if (message) form.append('message', message);
  if (gifUrl) form.append('gif_url', gifUrl);
  if (replyToId) form.append('reply_to_id', String(replyToId));
  files.forEach((f) => form.append('files', f));
  const res = await api.post<{ data: ChatMessage | SentUnread }>(`/api/chats/rooms/${roomId}/messages`, form, token, false, key);
  return res.data;
}
