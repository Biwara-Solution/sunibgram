'use client';

import type { ReactNode } from 'react';
import { X } from '@/components/ui/icons';
import type { Attachment } from './parts';

function Remove({ name, onClick }: { name: string; onClick: () => void }) {
  return (
    <button type="button" className="attachment-remove" aria-label={`Remove ${name}`} onClick={onClick}>
      <X size={18} />
    </button>
  );
}

interface AttachmentsProps {
  files: Attachment[];
  onRemove: (id: string) => void;
  /** Photos that are already in the post, when it is being edited. */
  children?: ReactNode;
}

export function Attachments({ files, onRemove, children }: AttachmentsProps) {
  const good = files.filter((f) => !f.problem);
  const bad = files.filter((f) => f.problem);
  return (
    <>
      <div className="attachments">
        {children}
        {good.map(({ id, url, isVideo }, i) => (
          <AttachmentTile key={id} url={url} isVideo={isVideo} name={`${isVideo ? 'video' : 'photo'} ${i + 1}`} onRemove={() => onRemove(id)} />
        ))}
      </div>
      {bad.map(({ id, file, problem }) => (
        <div key={id} className="attachment-problem">
          <div>
            <p className="truncate">{file.name}</p>
            <p role="alert" className="error-text">
              {problem}
            </p>
          </div>
          <button type="button" className="button is-small" onClick={() => onRemove(id)}>
            Remove
          </button>
        </div>
      ))}
    </>
  );
}

interface AttachmentTileProps {
  url: string;
  isVideo: boolean;
  name: string;
  onRemove: () => void;
}

export function AttachmentTile({ url, isVideo, name, onRemove }: AttachmentTileProps) {
  return (
    <div className="attachment">
      {isVideo ? (
        <video src={url} muted playsInline preload="metadata" aria-label={name} />
      ) : (
        // eslint-disable-next-line @next/next/no-img-element
        <img src={url} alt={name} width={210} height={210} />
      )}
      <Remove name={name} onClick={onRemove} />
    </div>
  );
}
