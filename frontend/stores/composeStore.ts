import { create } from 'zustand';
import type { ThreadItem } from '@/lib/services/threads';

export interface ComposeTarget {
  replyTo?: ThreadItem;
  /** Shown under the words of the new post. */
  quote?: ThreadItem;
  community?: { id: number; name: string };
  event?: { id: string; name: string };
}

interface ComposeStore {
  /** The window is open while this is set. */
  target?: ComposeTarget;
  openCompose: () => void;
  openComposeForCommunity: (id: number, name: string) => void;
  openComposeForEvent: (id: string, name: string) => void;
  openReply: (replyTo: ThreadItem) => void;
  openQuote: (quote: ThreadItem) => void;
  closeCompose: () => void;
}

export const useComposeStore = create<ComposeStore>((set) => ({
  openCompose: () => set({ target: {} }),
  openComposeForCommunity: (id, name) => set({ target: { community: { id, name } } }),
  openComposeForEvent: (id, name) => set({ target: { event: { id, name } } }),
  openReply: (replyTo) => set({ target: { replyTo } }),
  openQuote: (quote) => set({ target: { quote } }),
  closeCompose: () => set({ target: undefined }),
}));
