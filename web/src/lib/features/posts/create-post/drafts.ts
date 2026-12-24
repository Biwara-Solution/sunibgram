import type { ThreadItem } from '#lib/features/posts/post.ts';

export interface DraftPart {
  text: string;
  poll?: { labels: string[]; hours: number };
}

export interface Draft {
  id: string;
  savedAt: number;
  parts: DraftPart[];
  mentions: [string, number][];
  community?: { id: number; name: string };
  event?: { id: string; name: string };
  quote?: ThreadItem;
  replyPermission: string;
  day?: boolean;
}

// shortcut: drafts stay on this device and without their photos, move them to the server when people ask for them on a second device.
const keyOf = (userId: number) => `drafts:${userId}`;
const MAX_DRAFTS = 50;

/** Newest first. */
export function readDrafts(userId: number): Draft[] {
  try {
    return JSON.parse(localStorage.getItem(keyOf(userId)) ?? '[]') as Draft[];
  } catch {
    return [];
  }
}

function write(userId: number, drafts: Draft[]) {
  localStorage.setItem(keyOf(userId), JSON.stringify(drafts.slice(0, MAX_DRAFTS)));
}

/** Throws when the browser has no space or does not allow it. */
export function saveDraft(userId: number, draft: Draft) {
  write(userId, [draft, ...readDrafts(userId).filter((d) => d.id !== draft.id)]);
}

export function deleteDraft(userId: number, id: string) {
  write(userId, readDrafts(userId).filter((d) => d.id !== id));
}
