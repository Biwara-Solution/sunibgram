'use client';

import { useMutation } from '@tanstack/react-query';
import { useRef, useState } from 'react';
import { toast } from 'sonner';
import { Attachments } from '@/components/compose/Attachments';
import { MAX_FILES, prepareFiles, type Attachment } from '@/components/compose/parts';
import { Page } from '@/components/layout/Page';
import { Empty } from '@/components/ui/Empty';
import { Check, ImagePlus } from '@/components/ui/icons';
import { errorText } from '@/lib/errorText';
import { FEEDBACK_MAX, sendFeedback, type FeedbackType } from '@/lib/services/feedback';
import { useAuthStore } from '@/stores/authStore';
import { offWhile } from '@/lib/offWhile';

const MAX_MB = 5;

export default function FeedbackPage() {
  const token = useAuthStore((s) => s.token);
  const input = useRef<HTMLInputElement>(null);
  const [type, setType] = useState<FeedbackType>('bug');
  const [text, setText] = useState('');
  const [files, setFiles] = useState<Attachment[]>([]);
  const [preparing, setPreparing] = useState(false);

  const send = useMutation({
    mutationFn: () => sendFeedback(type, text, files.map((f) => f.file), token!),
    onSuccess: () => {
      files.forEach((f) => URL.revokeObjectURL(f.url));
      setText('');
      setFiles([]);
    },
  });

  const addFiles = async (chosen: File[]) => {
    setPreparing(true);
    const ready = await prepareFiles(chosen, MAX_MB).finally(() => setPreparing(false));
    if (files.length + ready.length > MAX_FILES) toast(`Up to ${MAX_FILES} pictures.`);
    setFiles((now) => [...now, ...ready].slice(0, MAX_FILES));
  };

  if (send.isSuccess) {
    return (
      <Page title="Send feedback" back="/settings">
        <div role="status">
          <Empty icon={<Check size={26} />} title="Sent. Thank you" text="An admin will read it.">
            <button type="button" className="button" onClick={() => send.reset()}>
              Send another
            </button>
          </Empty>
        </div>
      </Page>
    );
  }

  return (
    <Page title="Send feedback" back="/settings">
      <form
        className="edit-profile"
        onSubmit={(e) => {
          e.preventDefault();
          send.mutate();
        }}
      >
        <label className="field">
          What is it about?
          <select value={type} onChange={(e) => setType(e.target.value as FeedbackType)}>
            <option value="bug">Something is broken</option>
            <option value="feature_request">An idea for the app</option>
          </select>
        </label>
        <label className="field">
          {type === 'bug' ? 'What happened?' : 'What is your idea?'}
          <textarea
            rows={5}
            maxLength={FEEDBACK_MAX}
            value={text}
            placeholder={type === 'bug' ? 'What did you do, and what did you expect?' : 'What would it help you do?'}
            onChange={(e) => setText(e.target.value)}
          />
        </label>
        {files.length > 0 && (
          <Attachments
            files={files}
            onRemove={(id) => {
              URL.revokeObjectURL(files.find((f) => f.id === id)!.url);
              setFiles(files.filter((f) => f.id !== id));
            }}
          />
        )}
        <div>
          <button
            type="button"
            className="button"
            {...offWhile(preparing || files.length >= MAX_FILES)}
            onClick={() => input.current?.click()}
          >
            <ImagePlus size={18} />
            Add a screenshot
          </button>
          <input
            ref={input}
            type="file"
            hidden
            multiple
            accept="image/jpeg,image/png,image/webp"
            onChange={(e) => {
              void addFiles([...(e.target.files ?? [])]);
              e.target.value = '';
            }}
          />
          <small>Up to {MAX_FILES} pictures.</small>
        </div>
        {send.isError && (
          <p role="alert" className="error-text">
            {errorText(send.error, 'Not sent. Your text is still here. Try again.')}
          </p>
        )}
        <button
          type="submit"
          className="button is-solid"
          {...offWhile(!text.trim() || files.some((f) => f.problem) || preparing || send.isPending)}
        >
          Send feedback
        </button>
      </form>
    </Page>
  );
}
