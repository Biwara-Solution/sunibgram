import type { Part } from './parts.ts';
import type { ThreadItem } from '#lib/features/posts/post.ts';

export interface ComposeTarget {
  replyTo?: ThreadItem;
  /** Shown under the words of the new post. */
  quote?: ThreadItem;
  community?: { id: number; name: string };
  event?: { id: string; name: string };
  /** An old 24-hour post that is posted again. */
  again?: { part: Part; mentions: Map<string, number> };
}

/** The window for a new post. It is open while `target` is set. */
class Compose {
  target = $state.raw<ComposeTarget>();

  open(target: ComposeTarget = {}) {
    this.target = target;
  }

  close() {
    this.target = undefined;
  }
}

export const compose = new Compose();
