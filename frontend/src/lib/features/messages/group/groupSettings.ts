import type { ChatRoom } from '#lib/features/messages/room.ts';

export interface GroupSettingsProps {
  room: ChatRoom;
  onClose: () => void;
}
