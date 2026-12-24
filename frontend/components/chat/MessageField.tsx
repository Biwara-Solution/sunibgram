'use client';

import { useEffect, useId, useLayoutEffect, useRef, useState } from 'react';
import { Attachments } from '@/components/compose/Attachments';
import { EmojiPanel } from '@/components/compose/EmojiPanel';
import { MAX_FILES, newId, prepareFiles, type Attachment } from '@/components/compose/parts';
import { Check, ImagePlus, Mic, Send, Smile, X } from '@/components/ui/icons';
import { useEditMessage } from '@/hooks/chat/useEditMessage';
import { canRecord, useRecorder } from '@/hooks/chat/useRecorder';
import { errorText } from '@/lib/errorText';
import { sendTyping } from '@/lib/liveSocket';
import type { ChatMessage } from '@/lib/services/chat';
import { nameOf } from '@/lib/utils';
import { quoteText } from './Message';
import { minutes } from './VoiceNote';
import { offWhile } from '@/lib/offWhile';

const MAX_LENGTH = 5000;
const MAX_MB = 20;

/** What the reader is doing with an earlier message. */
export type Working = { on: 'reply' | 'edit'; message: ChatMessage };

interface MessageFieldProps {
  roomId: number;
  name: string;
  working?: Working;
  onStopWorking: () => void;
  onSend: (draft: { text?: string; files?: Attachment[]; gif?: string }) => void;
}

export function MessageField({ roomId, name, working, onStopWorking, onSend }: MessageFieldProps) {
  const field = useRef<HTMLTextAreaElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const noteId = useId();
  const [text, setText] = useState('');
  const [files, setFiles] = useState<Attachment[]>([]);
  const [showEmoji, setShowEmoji] = useState(false);
  const [note, setNote] = useState('');
  /** Files still being made ready. The message waits for them. */
  const [preparing, setPreparing] = useState(0);
  const edit = useEditMessage(roomId);
  const voice = useRecorder(setNote);
  const editing = working?.on === 'edit' ? working.message : undefined;

  // Editing takes the field over. What was being written comes back afterwards.
  const [draft, setDraft] = useState('');
  const [editedId, setEditedId] = useState<number>();
  if (editing?.chat_id !== editedId) {
    if (!editedId) setDraft(text);
    setEditedId(editing?.chat_id);
    setText(editing ? (editing.message ?? '') : draft);
  }

  useLayoutEffect(() => {
    const box = field.current;
    if (!box) return;
    box.style.height = 'auto';
    box.style.height = `${box.scrollHeight + 2}px`;
  }, [text, voice.seconds]);

  // On a phone the keyboard only opens when the reader asks for it.
  useEffect(() => {
    if (working || window.matchMedia('(min-width: 1000px) and (hover: hover)').matches) field.current?.focus();
  }, [working]);

  const typing = useRef<ReturnType<typeof setTimeout>>(undefined);
  const stopTyping = () => {
    if (!typing.current) return;
    clearTimeout(typing.current);
    typing.current = undefined;
    sendTyping(roomId, false);
  };
  const toldAt = useRef(0);
  const isTyping = () => {
    // Said again while it goes on, because the readers forget it after 6 seconds.
    if (!typing.current || Date.now() - toldAt.current > 3000) {
      sendTyping(roomId, true);
      toldAt.current = Date.now();
    }
    clearTimeout(typing.current);
    typing.current = setTimeout(stopTyping, 2000);
  };
  useEffect(
    () => () => {
      if (typing.current) sendTyping(roomId, false);
      clearTimeout(typing.current);
    },
    [roomId],
  );

  const words = text.trim();
  const tooLong = [...words].length - MAX_LENGTH;
  const broken = files.some((f) => f.problem);
  const isEmpty = !words && files.length === 0 && preparing === 0;
  const canSend = !isEmpty && tooLong <= 0 && !broken && !edit.isPending && (!!editing || preparing === 0);

  const send = () => {
    if (!canSend) return;
    stopTyping();
    setNote('');
    setShowEmoji(false);
    if (!editing) {
      onSend({ text: words || undefined, files });
      setText('');
      setFiles([]);
      return;
    }
    if (words === editing.message) return onStopWorking();
    edit.mutate(
      { chatId: editing.chat_id, message: words },
      {
        onSuccess: onStopWorking,
        onError: (error) => setNote(errorText(error, "Couldn't save the change. Try again.")),
      },
    );
  };

  const addFiles = async (chosen: File[]) => {
    const room = MAX_FILES - files.length - preparing;
    const tooMany = chosen.length > room ? `Up to ${MAX_FILES} photos or videos.` : '';
    if (chosen.length === 0) return;
    setNote(tooMany);
    if (room <= 0) return;
    const taken = chosen.slice(0, room);
    setPreparing((n) => n + taken.length);
    try {
      const ready = await prepareFiles(taken, MAX_MB);
      setFiles((now) => [...now, ...ready]);
    } finally {
      setPreparing((n) => n - taken.length);
    }
    field.current?.focus();
  };

  const insert = (emoji: string) => {
    const { selectionStart: from, selectionEnd: to } = field.current!;
    setText(text.slice(0, from) + emoji + text.slice(to));
    requestAnimationFrame(() => field.current?.setSelectionRange(from + emoji.length, from + emoji.length));
  };

  if (voice.seconds !== null) {
    return (
      <div className="message-field is-recording">
        <p role="timer">Recording, {minutes(voice.seconds)}</p>
        <button type="button" className="button" onClick={() => voice.stop()}>
          Delete
        </button>
        <button
          type="button"
          className="button is-solid"
          data-autofocus
          onClick={() =>
            voice.stop((file) =>
              onSend({ files: [{ id: newId(), file, url: URL.createObjectURL(file), isVideo: false }] }),
            )
          }
        >
          Send
        </button>
      </div>
    );
  }

  return (
    <div className="message-field">
      {working && (
        <div className="message-working">
          <p className="truncate">
            {editing
              ? 'Editing your message'
              : `Replying to ${nameOf(working.message.sender.username)}: ${quoteText(working.message)}`}
          </p>
          <button
            type="button"
            className="icon-button"
            aria-label={editing ? 'Stop editing' : 'Stop replying'}
            onClick={onStopWorking}
          >
            <X size={20} />
          </button>
        </div>
      )}
      {showEmoji && (
        <EmojiPanel
          onEmoji={insert}
          onGif={
            editing
              ? undefined
              : (gif) => {
                  setShowEmoji(false);
                  onSend({ gif });
                }
          }
        />
      )}
      <Attachments
        files={editing ? [] : files}
        onRemove={(id) => {
          URL.revokeObjectURL(files.find((f) => f.id === id)!.url);
          setFiles(files.filter((f) => f.id !== id));
        }}
      />
      {(note || preparing > 0 || tooLong > 0) && (
        <p id={noteId} role="status" className={tooLong > 0 ? 'error-text' : 'part-note'}>
          {tooLong > 0 ? `${tooLong} over the limit` : preparing > 0 ? 'Preparing photos' : note}
        </p>
      )}
      <form
        onSubmit={(e) => {
          e.preventDefault();
          send();
        }}
      >
        {!editing && (
          <button
            type="button"
            className="icon-button"
            aria-label="Add photos or video"
            title="Add photos or video"
            onClick={() => input.current?.click()}
          >
            <ImagePlus size={21} />
          </button>
        )}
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
        <textarea
          ref={field}
          rows={1}
          value={text}
          aria-label={`Message ${name}`}
          aria-describedby={note || preparing > 0 || tooLong > 0 ? noteId : undefined}
          placeholder={`Message ${name}`}
          enterKeyHint="send"
          onChange={(e) => {
            setText(e.target.value);
            if (editing) return;
            if (e.target.value) isTyping();
            else stopTyping();
          }}
          onPaste={(e) => {
            const pasted = [...e.clipboardData.files];
            if (pasted.length === 0 || editing) return;
            e.preventDefault();
            void addFiles(pasted);
          }}
          onKeyDown={(e) => {
            // Enter also ends a word in Japanese and Chinese keyboards.
            if (e.key === 'Enter' && !e.shiftKey && !e.nativeEvent.isComposing) {
              e.preventDefault();
              send();
            }
            if (e.key === 'Escape') {
              if (showEmoji) setShowEmoji(false);
              else if (working) onStopWorking();
            }
          }}
        />
        {isEmpty && !editing && canRecord() ? (
          <button
            type="button"
            className="icon-button"
            aria-label="Record a voice note"
            title="Record a voice note"
            {...offWhile(voice.asking)}
            onClick={() => {
              setNote('');
              setShowEmoji(false);
              void voice.start();
            }}
          >
            <Mic size={21} />
          </button>
        ) : (
          <button
            type="submit"
            className="icon-button is-send"
            aria-label={editing ? 'Save' : 'Send'}
            title={editing ? 'Save' : 'Send'}
            {...offWhile(!canSend)}
          >
            {editing ? <Check size={22} /> : <Send size={21} />}
          </button>
        )}
      </form>
    </div>
  );
}
