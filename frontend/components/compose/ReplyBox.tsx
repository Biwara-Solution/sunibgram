'use client';

import { useRef, useState, type Ref } from 'react';
import { toast } from 'sonner';
import { Avatar } from '@/components/shared/Avatar';
import { useCreatePost } from '@/hooks/useCreatePost';
import { useMyProfile } from '@/hooks/useMyProfile';
import { errorText } from '@/lib/errorText';
import type { ThreadItem } from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';
import type { MentionFieldHandle } from './MentionField';
import { canSend, forgetPreviews, newPart } from './parts';
import { PartFields } from './PartFields';
import { offWhile } from '@/lib/offWhile';

/** The reply field on the page of a post. */
export function ReplyBox({ post, ref }: { post: ThreadItem; ref?: Ref<MentionFieldHandle> }) {
  const username = useAuthStore((s) => s.user?.username) ?? '';
  const { data: me } = useMyProfile();
  const create = useCreatePost();
  const box = useRef<HTMLDivElement>(null);
  const [part, setPart] = useState(() => newPart());
  const [mentions] = useState(() => new Map<string, number>());

  const send = () =>
    create.mutate(
      { parts: [part], mentions, replyTo: post },
      {
        onSuccess: () => {
          forgetPreviews(part);
          setPart(newPart());
          toast('Posted');
          // The empty box turns the button off, which would drop the focus. On a phone the keyboard stays closed.
          if (window.matchMedia('(hover: hover)').matches) box.current?.querySelector('textarea')?.focus();
        },
      },
    );

  return (
    <div ref={box} className="reply-box post-row">
      <Avatar username={username} avatarUrl={me?.avatar} size={36} />
      <div>
        <PartFields
          fieldRef={ref}
          part={part}
          onChange={setPart}
          mentions={mentions}
          label="Your reply"
          placeholder={`Reply to ${post.author.username}`}
          end={
            <button
              type="button"
              className="button is-solid is-small"
              {...offWhile(!canSend(part) || create.isPending)}
              onClick={send}
            >
              {create.isPending ? 'Posting' : 'Post'}
            </button>
          }
        />
        {create.isError && (
          <p role="alert" className="error-text">
            Not sent. {errorText(create.error)}
          </p>
        )}
      </div>
    </div>
  );
}
