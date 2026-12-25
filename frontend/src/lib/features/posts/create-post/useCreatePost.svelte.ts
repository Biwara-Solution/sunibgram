import { useQueryClient, createMutation } from '@tanstack/svelte-query';
import type { Part } from './parts.ts';
import { encodeMentions } from '#lib/features/people/mention/mentions.ts';
import { createPost } from './api.ts';
import type { ThreadItem } from '#lib/features/posts/post.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';
import type { ComposeTarget } from './compose.svelte.ts';
import { addPost, postIdOf } from '#lib/features/posts/threadCache.ts';

export interface NewPosts extends ComposeTarget {
  parts: Part[];
  mentions: Map<string, number>;
  replyPermission?: string;
  day?: boolean;
  /** Continues a thread of which a part was sent before. */
  parentId?: number;
  /** Each post is final once it is sent, so the window can forget it at once. */
  onSent?: (part: Part, id: number) => void;
}

/** Sends one post, or several in a row that each answer the one before. Returns the first new id. */
export function useCreatePost() {
  const queryClient = useQueryClient();
  // The post that was tried last. Posted again without a change it keeps its key, so it is not made twice.
  let tried: { what: string; key?: string } | undefined;
  return createMutation(() => ({
    mutationFn: async ({
      parts,
      mentions,
      replyTo,
      quote,
      community,
      event,
      replyPermission,
      day,
      parentId,
      onSent,
    }: NewPosts) => {
      let above: ThreadItem | undefined = replyTo;
      let aboveId = parentId ?? (replyTo && postIdOf(replyTo));
      let firstId = 0;
      for (const part of parts) {
        const isReply = aboveId !== undefined;
        const what = JSON.stringify([
          aboveId,
          quote?.id,
          community?.id,
          event?.id,
          part.text,
          part.poll,
          part.files.map(({ file }) => [file.name, file.size, file.lastModified]),
        ]);
        if (tried?.what !== what) tried = { what, key: crypto.randomUUID?.() }; // missing on a page without https
        const sent = await createPost(
          {
            content: encodeMentions(part.text.trim(), mentions),
            files: part.files.map((f) => f.file),
            poll: part.poll && {
              options: part.poll.choices.map((c) => ({ label: c.label.trim(), image: c.image })),
              durationSeconds: part.poll.hours * 3600,
            },
            parentId: aboveId,
            ...(!isReply && {
              quoteId: quote && postIdOf(quote),
              communityId: community?.id,
              eventId: event?.id,
              replyPermission: community || day ? undefined : replyPermission,
              day,
            }),
          },
          auth.token!,
          tried.key,
        );
        tried = undefined;
        if ('stats' in sent) addPost(queryClient, sent, above);
        onSent?.(part, sent.id);
        firstId ||= sent.id;
        above = 'stats' in sent ? sent : undefined;
        aboveId = sent.id;
      }
      return firstId;
    },
  }));
}
