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

export interface UnreadRooms {
  unread: number[];
  muted: number[];
}
