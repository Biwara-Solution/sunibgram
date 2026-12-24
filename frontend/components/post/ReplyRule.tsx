'use client';

import { useState } from 'react';
import { toast } from 'sonner';
import { Modal } from '@/components/ui/Modal';
import { useReplyPermission } from '@/hooks/useThreadManagement';
import { REPLY_CHOICES, type ThreadItem } from '@/lib/services/threads';
import { offWhile } from '@/lib/offWhile';

/** Changes who can reply after posting. Replies that are already there stay. */
export function ReplyRule({ post, onClose }: { post: ThreadItem; onClose: () => void }) {
  const save = useReplyPermission(post);
  const now = post.reply_permission || REPLY_CHOICES[0].value;
  const [choice, setChoice] = useState(now);

  return (
    <Modal
      title="Who can reply"
      width={420}
      onClose={onClose}
      footer={
        <button
          type="button"
          className="button is-solid"
          style={{ width: '100%' }}
          {...offWhile(choice === now || save.isPending)}
          onClick={() =>
            save.mutate(choice, {
              onSuccess: () => {
                onClose();
                toast(REPLY_CHOICES.find((c) => c.value === choice)!.label);
              },
            })
          }
        >
          Save
        </button>
      }
    >
      <div style={{ padding: '16px 20px' }}>
        <fieldset className="choices">
          <legend className="sr-only">Who can reply</legend>
          {REPLY_CHOICES.map(({ value, label }) => (
            <label key={value} className="choice">
              <input type="radio" name="replies" value={value} checked={choice === value} onChange={() => setChoice(value)} />
              {label}
            </label>
          ))}
        </fieldset>
        {save.isError && (
          <p role="alert" className="error-text">
            Couldn&apos;t save. Try again.
          </p>
        )}
      </div>
    </Modal>
  );
}
