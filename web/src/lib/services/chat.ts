import { api } from '#lib/api.ts';
import { cursorQuery } from './threads.ts';

export interface ChatSender {
  id: number;
  username: string;
}

export interface ChatMedia {
  media_id: number;
  url: string;
  /** A smaller copy of a photo, for the conversation. */
  small_url?: string;
  media_type: string;
  file_size: number;
}

export interface ChatReactionSummary {
  emoji: string;
  count: number;
  user_ids: number[];
}

export interface ChatReplyInfo {
  chat_id: number;
  sender: ChatSender;
  message: string | null;
  gif_url?: string | null;
  deleted?: boolean;
}

export interface SharedThreadAuthor {
  user_id: number;
  username: string;
  name: string;
}

export interface SharedThreadEmbed {
  thread_id: number;
  content: string;
  author?: SharedThreadAuthor | null;
  community_name?: string | null;
  created_at?: string | null;
  deleted: boolean;
  is_day_post?: boolean;
}

export interface ChatMessage {
  chat_id: number;
  room_id: number;
  sender: ChatSender;
  reply_to?: ChatReplyInfo | null;
  message: string | null;
  gif_url?: string | null;
  shared_thread?: SharedThreadEmbed | null;
  media: ChatMedia[];
  reactions?: ChatReactionSummary[];
  is_edited?: boolean;
  edited_at?: string | null;
  deleted_at: string | null;
  created_at: string;
}

/** A message that the server does not have yet. Its chat_id is below zero. */
export interface OutgoingMessage extends ChatMessage {
  files: File[];
  /** Stays the same when it is sent again, so it never arrives twice. */
  key?: string;
  /** Why it was not sent. */
  problem?: string;
}

export interface ChatRoomParticipant {
  user_id: number;
  username: string;
  name: string;
  faculty_name: string;
  avatar_url?: string | null;
}

export interface LastMessagePreview {
  chat_id: number;
  sender_id: number;
  sender_username: string;
  message: string | null;
  gif_url?: string | null;
  /** Of the first file. */
  media_type?: string;
  shared_post?: boolean;
  created_at: string;
}

export interface ChatRoom {
  room_id: number;
  name: string | null;
  description: string | null;
  avatar_url: string | null;
  type: 'private' | 'group';
  member_count: number;
  is_muted: boolean;
  unread_count: number;
  /** May delete the group and remove people. */
  is_owner: boolean;
  blocked_by?: 'you' | 'them';
  other_user?: ChatRoomParticipant | null;
  last_message?: LastMessagePreview | null;
  created_at: string;
  updated_at: string;
}

export interface GroupMember {
  user_id: number;
  username: string;
  name: string;
  faculty_name: string;
  avatar_url: string;
}

export interface ChatRoomsResponse {
  data: ChatRoom[];
  meta: { next_cursor?: string };
}

export interface ChatMessagesResponse {
  data: ChatMessage[];
  /** Every member has read the messages up to read_up_to. read_at is when someone else last read. */
  meta: { read_up_to: number; read_at?: string; next_cursor?: string };
}

export function getMyRooms(token: string, cursor?: string): Promise<ChatRoomsResponse> {
  return api.get<ChatRoomsResponse>(`/api/chats/rooms${cursorQuery({ cursor, limit: 30 })}`, token);
}

export interface UnreadRooms {
  unread: number[];
  muted: number[];
}

export function getUnreadRooms(token: string): Promise<UnreadRooms> {
  return api.get<UnreadRooms>('/api/chats/unread', token);
}

export function getRoom(roomId: number, token: string): Promise<ChatRoom> {
  return api.get<ChatRoom>(`/api/chats/rooms/${roomId}`, token);
}

export function getMessages(roomId: number, token: string, cursor?: string): Promise<ChatMessagesResponse> {
  return api.get<ChatMessagesResponse>(
    `/api/chats/rooms/${roomId}/messages${cursorQuery({ cursor, limit: 40 })}`,
    token
  );
}

export async function sendMessage(
  roomId: number,
  message: string | null,
  files: File[],
  token: string,
  gifUrl?: string | null,
  replyToId?: number | null,
  key?: string,
): Promise<ChatMessage> {
  const form = new FormData();
  if (message) form.append('message', message);
  if (gifUrl) form.append('gif_url', gifUrl);
  if (replyToId) form.append('reply_to_id', String(replyToId));
  files.forEach((f) => form.append('files', f));
  const res = await api.post<{ data: ChatMessage }>(`/api/chats/rooms/${roomId}/messages`, form, token, false, key);
  return res.data;
}

export function createPrivateRoom(
  targetUserId: number,
  token: string
): Promise<{ room_id: number }> {
  return api.post<{ room_id: number }>(
    '/api/chats/rooms/private',
    { target_user_id: targetUserId },
    token
  );
}

export function createGroupRoom(
  name: string,
  memberIds: number[],
  description: string | undefined,
  token: string
): Promise<{ room_id: number }> {
  return api.post<{ room_id: number }>(
    '/api/chats/rooms/group',
    { name, member_ids: memberIds, description },
    token
  );
}

export async function updateGroupRoom(
  roomId: number,
  name: string,
  description: string | undefined,
  avatar: File | null,
  token: string
): Promise<void> {
  const form = new FormData();
  form.append('name', name);
  if (description) form.append('description', description);
  if (avatar) form.append('avatar', avatar);
  await api.patch<unknown>(`/api/chats/rooms/${roomId}`, form, token);
}

export function getGroupMembers(roomId: number, token: string): Promise<{ data: GroupMember[] }> {
  return api.get<{ data: GroupMember[] }>(`/api/chats/rooms/${roomId}/members`, token);
}

export async function addGroupMembers(roomId: number, userIds: number[], token: string): Promise<void> {
  await api.post<unknown>(`/api/chats/rooms/${roomId}/members`, { user_ids: userIds }, token);
}

export async function removeGroupMember(roomId: number, userId: number, token: string): Promise<void> {
  await api.delete<unknown>(`/api/chats/rooms/${roomId}/members/${userId}`, token);
}

export async function deleteGroup(roomId: number, token: string): Promise<void> {
  await api.delete<unknown>(`/api/chats/rooms/${roomId}`, token);
}

export async function toggleMuteRoom(roomId: number, token: string): Promise<{ is_muted: boolean }> {
  return api.post<{ is_muted: boolean }>(`/api/chats/rooms/${roomId}/mute`, {}, token);
}

export async function leaveGroup(roomId: number, token: string): Promise<void> {
  await api.delete<unknown>(`/api/chats/rooms/${roomId}/leave`, token);
}

export async function unsendMessage(chatId: number, token: string): Promise<void> {
  await api.delete<unknown>(`/api/chats/messages/${chatId}`, token);
}

export async function editMessage(chatId: number, message: string, token: string): Promise<void> {
  await api.patch<unknown>(`/api/chats/messages/${chatId}`, { message }, token);
}

export async function markRead(roomId: number, chatId: number, token: string): Promise<void> {
  await api.post<unknown>('/api/chats/messages/read', { room_id: roomId, chat_id: chatId }, token);
}

export async function addReaction(chatId: number, emoji: string, token: string): Promise<void> {
  await api.post<unknown>(`/api/chats/messages/${chatId}/reactions`, { emoji }, token);
}

export async function removeReaction(chatId: number, emoji: string, token: string): Promise<void> {
  await api.delete<unknown>(
    `/api/chats/messages/${chatId}/reactions/${encodeURIComponent(emoji)}`,
    token
  );
}
