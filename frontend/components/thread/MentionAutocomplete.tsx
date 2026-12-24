'use client';

import { useEffect, useLayoutEffect, useRef, type RefObject } from 'react';
import { Avatar } from '@/components/shared/Avatar';
import { useMentionSearch } from '@/hooks/thread/useMentionSearch';
import type { MentionUser } from '@/lib/services/threads';

export const mentionOptionId = (listId: string, index: number) => `${listId}-${index}`;

interface MentionAutocompleteProps {
  id?: string;
  query: string;
  /** The text field. */
  anchor: RefObject<HTMLTextAreaElement | null>;
  mentionStart: number;
  caretIndex: number;
  activeIndex: number;
  onActiveIndexChange: (i: number) => void;
  onSelect: (user: MentionUser) => void;
  onClose: () => void;
  onResults?: (results: MentionUser[]) => void;
}

const MIRROR_COPIED_PROPS = [
  'box-sizing',
  'width',
  'height',
  'overflow-x',
  'overflow-y',
  'border-top-width',
  'border-right-width',
  'border-bottom-width',
  'border-left-width',
  'border-style',
  'padding-top',
  'padding-right',
  'padding-bottom',
  'padding-left',
  'font-style',
  'font-variant',
  'font-weight',
  'font-stretch',
  'font-size',
  'font-size-adjust',
  'line-height',
  'font-family',
  'text-align',
  'text-transform',
  'text-indent',
  'text-decoration',
  'letter-spacing',
  'word-spacing',
  'tab-size',
  'white-space',
  'word-break',
  'overflow-wrap',
] as const;

function getCaretCoordinates(el: HTMLTextAreaElement, position: number): { top: number; left: number; height: number } {
  const doc = el.ownerDocument;
  const div = doc.createElement('div');
  const style = div.style;
  const computed = window.getComputedStyle(el);

  style.position = 'absolute';
  style.visibility = 'hidden';
  style.top = '0';
  style.left = '0';
  style.whiteSpace = 'pre-wrap';
  style.wordWrap = 'break-word';

  for (const prop of MIRROR_COPIED_PROPS) {
    style.setProperty(prop, computed.getPropertyValue(prop));
  }

  div.textContent = el.value.substring(0, position);
  const span = doc.createElement('span');
  span.textContent = el.value.substring(position) || '.';
  div.appendChild(span);
  doc.body.appendChild(div);

  const top = span.offsetTop;
  const left = span.offsetLeft;
  const height = parseInt(computed.lineHeight, 10) || parseInt(computed.fontSize, 10) * 1.2;

  doc.body.removeChild(div);
  return { top, left, height };
}

export function MentionAutocomplete({
  id = 'mentions',
  query,
  anchor,
  mentionStart,
  caretIndex,
  activeIndex,
  onActiveIndexChange,
  onSelect,
  onClose,
  onResults,
}: MentionAutocompleteProps) {
  const { data, isLoading, isError, refetch } = useMentionSearch(query, true);
  const results = data ?? [];
  const popoverRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    onResults?.(data ?? []);
  }, [data, onResults]);

  const count = results.length;
  useLayoutEffect(() => {
    const box = popoverRef.current;
    const anchorEl = anchor.current;
    if (!anchorEl || !box) return;
    // A popover, so a window or a scroll area around the text cannot cut it off.
    if (!box.matches(':popover-open')) box.showPopover();
    const place = () => {
      const field = anchorEl.getBoundingClientRect();
      const start = getCaretCoordinates(anchorEl, mentionStart);
      const caret = getCaretCoordinates(anchorEl, caretIndex);
      const line = field.top + caret.top - anchorEl.scrollTop;
      const below = line + caret.height + 6;
      const fits = below + box.offsetHeight + 8 <= window.innerHeight;
      box.style.top = `${fits ? below : Math.max(8, line - box.offsetHeight - 6)}px`;
      box.style.left = `${Math.max(8, Math.min(field.left + start.left, window.innerWidth - box.offsetWidth - 8))}px`;
    };
    place();
    window.addEventListener('scroll', place, true);
    window.addEventListener('resize', place);
    return () => {
      window.removeEventListener('scroll', place, true);
      window.removeEventListener('resize', place);
    };
  }, [anchor, mentionStart, caretIndex, count, isLoading, isError]);

  useEffect(() => {
    const onDown = (e: MouseEvent) => {
      const t = e.target as Node;
      if (popoverRef.current?.contains(t)) return;
      if (anchor.current?.contains(t)) return;
      onClose();
    };
    document.addEventListener('mousedown', onDown);
    return () => document.removeEventListener('mousedown', onDown);
  }, [anchor, onClose]);

  return (
    <div ref={popoverRef} id={id} popover="manual" role="listbox" aria-label="People" className="menu mention-list">
      {isLoading && <p role="status">Searching</p>}
      {isError && !data ? (
        <p role="alert">
          Couldn&apos;t load people.{' '}
          {/* The cursor stays in the text. */}
          <button type="button" className="link" onMouseDown={(e) => e.preventDefault()} onClick={() => void refetch()}>
            Try again
          </button>
        </p>
      ) : (
        !isLoading && count === 0 && <p>No one found</p>
      )}
      {results.map((user, i) => (
        <div
          key={user.user_id}
          id={mentionOptionId(id, i)}
          role="option"
          aria-selected={i === activeIndex}
          className="mention-option"
          onPointerEnter={() => onActiveIndexChange(i)}
          // Before the text field loses the cursor.
          onMouseDown={(e) => {
            e.preventDefault();
            onSelect(user);
          }}
        >
          <Avatar username={user.username} avatarUrl={user.user_profile || null} size={32} />
          <span className="truncate">
            <b>{user.username}</b> {user.name}
          </span>
        </div>
      ))}
    </div>
  );
}
