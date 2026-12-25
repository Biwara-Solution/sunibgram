import type { ChatReplyInfo } from '#lib/features/messages/room.ts';

export type MessageAction = 'reply' | 'react' | 'edit' | 'delete';

export const quoteText = ({ deleted, message, gif_url }: ChatReplyInfo) =>
  deleted ? 'Message deleted' : message || (gif_url ? 'GIF' : 'Photo, video or voice note');
