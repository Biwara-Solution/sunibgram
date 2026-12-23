import { create } from 'zustand';
import type { ThreadItem } from '@/lib/services/threads';

export interface ComposeTarget {
  replyTo?: ThreadItem;
  community?: { id: number; name: string };
  event?: { id: string; name: string; official?: boolean };
}

interface ComposeStore {
  /** The window is open while this is set. */
  target?: ComposeTarget;
  openCompose: () => void;
  openComposeForCommunity: (id: number, name: string) => void;
  openComposeForEvent: (id: string, name: string) => void;
  openOfficialEventPost: (id: string, name: string) => void;
  openReply: (replyTo: ThreadItem) => void;
  closeCompose: () => void;
}

export const useComposeStore = create<ComposeStore>((set) => ({
  openCompose: () => set({ target: {} }),
  openComposeForCommunity: (id, name) => set({ target: { community: { id, name } } }),
  openComposeForEvent: (id, name) => set({ target: { event: { id, name } } }),
  openOfficialEventPost: (id, name) => set({ target: { event: { id, name, official: true } } }),
  openReply: (replyTo) => set({ target: { replyTo } }),
  closeCompose: () => set({ target: undefined }),
}));
