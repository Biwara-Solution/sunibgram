'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import type { Part } from '@/components/compose/parts';
import { encodeMentions } from '@/lib/mentions';
import { createPost, type ThreadItem } from '@/lib/services/threads';
import { addPost, postIdOf } from '@/lib/threadCache';
import { useAuthStore } from '@/stores/authStore';
import type { ComposeTarget } from '@/stores/composeStore';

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
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: async ({ parts, mentions, replyTo, quote, community, event, replyPermission, day, parentId, onSent }: NewPosts) => {
      let above: ThreadItem | undefined = replyTo;
      let aboveId = parentId ?? (replyTo && postIdOf(replyTo));
      let firstId = 0;
      for (const part of parts) {
        const isReply = aboveId !== undefined;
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
          token!,
        );
        if ('stats' in sent) addPost(queryClient, sent, above);
        onSent?.(part, sent.id);
        firstId ||= sent.id;
        above = 'stats' in sent ? sent : undefined;
        aboveId = sent.id;
      }
      return firstId;
    },
  });
}
