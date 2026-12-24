'use client';

import { useState } from 'react';
import { isVideo } from '@/components/post/PostMedia';
import { useEditPost } from '@/hooks/useThreadManagement';
import { errorText } from '@/lib/errorText';
import { decodeMentionsForEditing, encodeMentions } from '@/lib/mentions';
import type { ThreadItem } from '@/lib/services/threads';
import { AttachmentTile } from './Attachments';
import { charsLeft, forgetPreviews, newPart } from './parts';
import { PartFields } from './PartFields';
import { offWhile } from '@/lib/offWhile';

/** Changes a post in the place where it is read. A poll stays as it is, because people voted on it. */
export function EditPost({ post, onClose }: { post: ThreadItem; onClose: () => void }) {
  const edit = useEditPost(post);
  const [{ text, mentionMap }] = useState(() => decodeMentionsForEditing(post.content));
  const [part, setPart] = useState(() => newPart(text));
  const [kept, setKept] = useState(post.media);

  const isEmpty = !part.text.trim() && kept.length === 0 && part.files.length === 0 && !post.poll;
  const ready =
    !isEmpty && !part.preparing && charsLeft(part.text) >= 0 && !part.files.some((f) => f.problem) && !edit.isPending;
  const close = () => {
    forgetPreviews(part);
    onClose();
  };

  return (
    <div className="edit-post">
      <PartFields
        part={part}
        onChange={setPart}
        mentions={mentionMap}
        label="Edit your post"
        autoFocus
        keptFiles={kept.length}
        kept={kept.map((m, i) => (
          <AttachmentTile
            key={m.media_id}
            url={m.url}
            isVideo={isVideo(m.url)}
            name={`photo ${i + 1}`}
            onRemove={() => setKept((list) => list.filter((k) => k.media_id !== m.media_id))}
          />
        ))}
      />
      {edit.isError && (
        <p role="alert" className="error-text">
          Not saved. {errorText(edit.error)}
        </p>
      )}
      <div className="ask-buttons">
        <button type="button" className="button" {...offWhile(edit.isPending)} onClick={close}>
          Cancel
        </button>
        <button
          type="button"
          className="button is-solid"
          {...offWhile(!ready)}
          onClick={() =>
            edit.mutate(
              {
                content: encodeMentions(part.text.trim(), mentionMap),
                files: part.files.map((f) => f.file),
                keepMediaIds: kept.map((m) => m.media_id),
              },
              { onSuccess: close },
            )
          }
        >
          {edit.isPending ? 'Saving' : 'Save'}
        </button>
      </div>
    </div>
  );
}
