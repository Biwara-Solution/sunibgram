import type { ChatRoom } from '#lib/services/chat.ts';

export interface GroupSettingsProps {
  room: ChatRoom;
  onClose: () => void;
}
