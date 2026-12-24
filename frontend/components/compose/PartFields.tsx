'use client';

import { useImperativeHandle, useRef, useState, type ReactNode, type Ref } from 'react';
import { ImagePlus, PollBars, Smile } from '@/components/ui/icons';
import { fetchFile } from '@/lib/fetchFile';
import { offWhile } from '@/lib/offWhile';
import { Attachments } from './Attachments';
import { EmojiPanel } from './EmojiPanel';
import { MentionField, type MentionFieldHandle } from './MentionField';
import { charsLeft, MAX_FILES, newChoice, prepareFiles, type ChangePart, type Part } from './parts';
import { PollFields } from './PollFields';

interface PartFieldsProps {
  part: Part;
  onChange: ChangePart;
  mentions: Map<string, number>;
  label: string;
  placeholder?: string;
  autoFocus?: boolean;
  allowPoll?: boolean;
  /** How many photos the post has already, when it is being edited. */
  keptFiles?: number;
  /** Those photos. */
  kept?: ReactNode;
  /** More buttons beside the photo button. */
  tools?: ReactNode;
  /** Sits at the end of the row with the tools. */
  end?: ReactNode;
  fieldRef?: Ref<MentionFieldHandle>;
}

/** The text of one post with its photos, its poll and the buttons that add them. */
export function PartFields({
  part, onChange, mentions, label, placeholder, autoFocus, allowPoll, keptFiles = 0, kept, tools, end, fieldRef,
}: PartFieldsProps) {
  const field = useRef<MentionFieldHandle>(null);
  const input = useRef<HTMLInputElement>(null);
  const [showEmoji, setShowEmoji] = useState(false);
  const [note, setNote] = useState('');
  useImperativeHandle(
    fieldRef,
    () => ({ insert: (text) => field.current?.insert(text), focus: () => field.current?.focus() }),
    [],
  );
  const left = charsLeft(part.text);
  const preparing = part.preparing ?? 0;
  const room = MAX_FILES - keptFiles - part.files.length - preparing;

  /** Files on their way already take their places, and the post waits for them. */
  const attach = async (count: number, load: () => Promise<File[]>) => {
    const count_ = (by: number) => onChange((p) => ({ ...p, preparing: Math.max(0, (p.preparing ?? 0) + by) }));
    count_(count);
    try {
      const files = await prepareFiles(await load());
      onChange((p) => ({ ...p, files: [...p.files, ...files] }));
    } finally {
      count_(-count);
    }
  };

  const addFiles = async (chosen: File[]) => {
    setNote(chosen.length > room ? `Up to ${MAX_FILES} photos or videos.` : '');
    if (room <= 0 || chosen.length === 0) return;
    const taken = chosen.slice(0, room);
    await attach(taken.length, async () => taken);
  };

  const addGif = async (url: string) => {
    setShowEmoji(false);
    setNote('');
    try {
      await attach(1, async () => [await fetchFile(url)]);
    } catch {
      setNote("Couldn't add that GIF.");
    }
  };

  return (
    <>
      <MentionField
        ref={field}
        value={part.text}
        onChange={(text) => onChange((p) => ({ ...p, text }))}
        mentions={mentions}
        label={label}
        placeholder={placeholder}
        autoFocus={autoFocus}
      />
      {(part.files.length > 0 || keptFiles > 0) && (
        <Attachments
          files={part.files}
          onRemove={(id) =>
            onChange((p) => {
              const gone = p.files.find((f) => f.id === id);
              if (gone) URL.revokeObjectURL(gone.url);
              return { ...p, files: p.files.filter((f) => f.id !== id) };
            })
          }
        >
          {kept}
        </Attachments>
      )}
      {part.poll && (
        <PollFields
          poll={part.poll}
          onChange={(change) => onChange((p) => (p.poll ? { ...p, poll: change(p.poll) } : p))}
          onRemove={() => onChange((p) => ({ ...p, poll: undefined }))}
        />
      )}
      {(preparing > 0 || note) && (
        <p role="status" className="part-note">
          {preparing > 0 ? 'Preparing photos' : note}
        </p>
      )}
      <div className="part-tools">
        {!part.poll && (
          <>
            <button
              type="button"
              className="icon-button"
              aria-label="Add photos or video"
              title="Add photos or video"
              {...offWhile(room <= 0)}
              onClick={() => input.current?.click()}
            >
              <ImagePlus size={21} />
            </button>
            <input
              ref={input}
              type="file"
              hidden
              multiple
              accept="image/jpeg,image/png,image/webp,image/gif,video/mp4,video/quicktime,video/x-msvideo"
              onChange={(e) => {
                void addFiles([...(e.target.files ?? [])]);
                e.target.value = '';
              }}
            />
          </>
        )}
        <button
          type="button"
          className="icon-button"
          aria-label="Add a GIF or emoji"
          title="Add a GIF or emoji"
          aria-expanded={showEmoji}
          onClick={() => setShowEmoji(!showEmoji)}
        >
          <Smile size={21} />
        </button>
        {allowPoll && part.files.length === 0 && preparing === 0 && !part.poll && (
          <button
            type="button"
            className="icon-button"
            aria-label="Add a poll"
            title="Add a poll"
            onClick={() => onChange((p) => ({ ...p, poll: { choices: [newChoice(), newChoice()], hours: 24 } }))}
          >
            <PollBars size={21} />
          </button>
        )}
        {tools}
        <span aria-live="polite" className={left < 0 ? 'part-count error-text' : 'part-count'}>
          {left < 0 ? `${-left} over the limit` : left <= 100 && left}
        </span>
        {end}
      </div>
      {showEmoji && (
        <EmojiPanel
          onEmoji={(emoji) => field.current?.insert(emoji)}
          onGif={part.poll || room <= 0 ? undefined : (url) => void addGif(url)}
        />
      )}
    </>
  );
}
