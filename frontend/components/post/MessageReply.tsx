'use client';

import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { toast } from 'sonner';
import { Modal } from '@/components/ui/Modal';
import { useShareViaChat } from '@/hooks/useShareThread';
import { errorText } from '@/lib/errorText';
import type { ThreadItem } from '@/lib/services/threads';
import { postIdOf } from '@/lib/threadCache';
import { QuotedPost } from './QuotedPost';
import { offWhile } from '@/lib/offWhile';

/** Answers a 24-hour post. Only its author reads it, in Messages. */
export function MessageReply({ post, onClose }: { post: ThreadItem; onClose: () => void }) {
  const router = useRouter();
  const send = useShareViaChat();
  const [text, setText] = useState('');
  const { id: authorId, username } = post.author;

  return (
    <Modal
      title="Reply in a message"
      closeLabel="Cancel"
      width={460}
      onClose={onClose}
      footer={
        <button
          type="button"
          className="button is-solid"
          style={{ marginLeft: 'auto' }}
          {...offWhile(!text.trim() || send.isPending)}
          onClick={() =>
            send.mutate(
              { threadId: postIdOf(post), userIds: [authorId], message: text },
              {
                onSuccess: () => {
                  onClose();
                  toast(`Sent to ${username}`, { action: { label: 'View', onClick: () => router.push('/messages') } });
                },
              },
            )
          }
        >
          {send.isPending ? 'Sending' : 'Send'}
        </button>
      }
    >
      <div style={{ padding: '6px 20px 16px' }}>
        <QuotedPost id={postIdOf(post)} post={post} still />
        <label className="field" style={{ marginTop: 16 }}>
          <span>Message to {username}</span>
          <textarea data-autofocus rows={3} maxLength={5000} value={text} onChange={(e) => setText(e.target.value)} />
        </label>
        {send.isError && (
          <p role="alert" className="error-text">
            Not sent. {errorText(send.error, 'Try again.')}
          </p>
        )}
      </div>
    </Modal>
  );
}
