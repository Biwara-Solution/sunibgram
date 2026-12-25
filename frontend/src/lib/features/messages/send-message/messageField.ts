import type { ChatMessage } from '#lib/features/messages/room.ts';
import type { Attachment } from '#lib/features/posts/create-post/parts.ts';

/** What the reader is doing with an earlier message. */
export type Working = { on: 'reply' | 'edit'; message: ChatMessage };

/** The server takes 25 MB for one request, with the text and what stands around the files. */
export const TOGETHER_MB = 24;

/** Leaves out what makes the message too big as a whole. A file with a problem of its own stays, to show it. */
export function addFitting(files: Attachment[], more: Attachment[]): Attachment[] {
  const all = [...files];
  for (const next of more) {
    const size = [...all, next].reduce((sum, f) => sum + f.file.size, 0);
    if (next.problem || size <= TOGETHER_MB * 1024 * 1024) all.push(next);
  }
  return all;
}
