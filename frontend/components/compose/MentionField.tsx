'use client';

import { useCallback, useId, useImperativeHandle, useLayoutEffect, useRef, useState, type KeyboardEvent, type Ref } from 'react';
import { MentionAutocomplete, mentionOptionId } from '@/components/thread/MentionAutocomplete';
import type { MentionUser } from '@/lib/services/threads';

export interface MentionFieldHandle {
  insert: (text: string) => void;
  focus: () => void;
}

interface MentionFieldProps {
  ref?: Ref<MentionFieldHandle>;
  value: string;
  onChange: (value: string) => void;
  /** Gets the id of everyone picked from the list. Pass it to encodeMentions before sending. */
  mentions: Map<string, number>;
  label: string;
  placeholder?: string;
  autoFocus?: boolean;
}

/** The `@name` the cursor is in, if there is one. */
function mentionAt(text: string, caret: number) {
  const found = /(?:^|\s)@([a-zA-Z0-9_.]{0,30})$/.exec(text.slice(0, caret));
  return found ? { query: found[1], start: caret - found[1].length - 1, end: caret } : undefined;
}

/** A text field that grows with its text and offers people after an @. */
export function MentionField({ ref, value, onChange, mentions, label, placeholder, autoFocus }: MentionFieldProps) {
  const field = useRef<HTMLTextAreaElement>(null);
  const [mention, setMention] = useState<ReturnType<typeof mentionAt>>();
  const [people, setPeople] = useState<MentionUser[]>([]);
  const [at, setAt] = useState(0);
  const caret = useRef<number>(undefined);
  const listId = useId();
  const isOpen = !!mention?.query && people.length > 0;

  useLayoutEffect(() => {
    const el = field.current;
    if (!el) return;
    el.style.height = 'auto';
    el.style.height = `${el.scrollHeight}px`;
    if (caret.current === undefined) return;
    el.focus();
    el.setSelectionRange(caret.current, caret.current);
    caret.current = undefined;
  }, [value]);

  const replace = (start: number, end: number, text: string) => {
    caret.current = start + text.length;
    onChange(value.slice(0, start) + text + value.slice(end));
  };

  useImperativeHandle(ref, () => ({
    insert: (text) => replace(field.current?.selectionStart ?? value.length, field.current?.selectionEnd ?? value.length, text),
    focus: () => field.current?.focus(),
  }));

  const pick = (person: MentionUser) => {
    if (!mention) return;
    mentions.set(person.username, Number(person.user_id));
    replace(mention.start, mention.end, `@${person.username} `);
    setMention(undefined);
  };

  const showPeople = useCallback((found: MentionUser[]) => {
    setPeople(found);
    setAt(0);
  }, []);

  const onKeyDown = (e: KeyboardEvent) => {
    if (!mention?.query || (!isOpen && e.key !== 'Escape')) return;
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step) setAt((at + step + people.length) % people.length);
    else if (e.key === 'Enter' || e.key === 'Tab') pick(people[at]);
    else if (e.key === 'Escape') setMention(undefined);
    else return;
    e.preventDefault();
    e.stopPropagation();
  };

  return (
    <>
      <textarea
        ref={field}
        className="mention-field"
        rows={1}
        value={value}
        placeholder={placeholder}
        autoFocus={autoFocus}
        data-autofocus={autoFocus || undefined}
        aria-label={label}
        role="combobox"
        aria-autocomplete="list"
        aria-expanded={isOpen}
        aria-controls={listId}
        aria-activedescendant={isOpen ? mentionOptionId(listId, at) : undefined}
        onChange={(e) => {
          onChange(e.target.value);
          setMention(mentionAt(e.target.value, e.target.selectionStart));
        }}
        onKeyDown={onKeyDown}
      />
      {mention?.query && (
        <MentionAutocomplete
          id={listId}
          query={mention.query}
          anchor={field}
          mentionStart={mention.start}
          caretIndex={mention.end}
          activeIndex={at}
          onActiveIndexChange={setAt}
          onSelect={pick}
          onClose={() => setMention(undefined)}
          onResults={showPeople}
        />
      )}
    </>
  );
}
