'use client';

import { useState } from 'react';
import { flushSync } from 'react-dom';
import { ChevronDown } from '@/components/ui/icons';
import { Modal } from '@/components/ui/Modal';
import { useFeedLinks, useSaveFeedOrder } from '@/hooks/useFeeds';
import { errorText } from '@/lib/errorText';
import { offWhile } from '@/lib/offWhile';

/** Buttons as well as dragging, so it works with a keyboard and on a phone. */
export function FeedOrder({ onClose }: { onClose: () => void }) {
  const [feeds, setFeeds] = useState(useFeedLinks());
  const [dragged, setDragged] = useState<string>();
  const [said, setSaid] = useState('');
  const save = useSaveFeedOrder();

  const move = (key: string, to: number) => {
    const feed = feeds.find((f) => f.key === key);
    if (!feed || to < 0 || to >= feeds.length) return;
    const rest = feeds.filter((f) => f !== feed);
    setFeeds([...rest.slice(0, to), feed, ...rest.slice(to)]);
    setSaid(`${feed.label}, ${to + 1} of ${feeds.length}`);
  };

  const press = (key: string, to: number, button: HTMLButtonElement) => {
    flushSync(() => move(key, to));
    // A row that moves in the page loses the focus.
    button.focus();
  };

  return (
    <Modal
      title="Order of your feeds"
      closeLabel="Cancel"
      width={460}
      onClose={onClose}
      action={
        <button
          type="button"
          className="button is-solid is-small"
          {...offWhile(save.isPending)}
          onClick={() => save.mutate(feeds.map((f) => f.key), { onSuccess: onClose })}
        >
          Save
        </button>
      }
    >
      {save.isError && (
        <p role="alert" className="error-text" style={{ margin: '12px 20px' }}>
          {errorText(save.error, "Couldn't save the order. Try again.")}
        </p>
      )}
      <ol className="feed-order">
        {feeds.map((feed, i) => (
          <li
            key={feed.key}
            draggable
            data-dragged={dragged === feed.key || undefined}
            onDragStart={(e) => {
              e.dataTransfer.effectAllowed = 'move';
              e.dataTransfer.setData('text/plain', feed.label);
              setDragged(feed.key);
            }}
            onDragOver={(e) => {
              if (!dragged) return;
              e.preventDefault();
              if (dragged !== feed.key) move(dragged, i);
            }}
            onDrop={(e) => e.preventDefault()}
            onDragEnd={() => setDragged(undefined)}
          >
            <span className="truncate">{feed.label}</span>
            {/* At the end of the list a button keeps the focus, so it is not disabled for the browser. */}
            <button
              type="button"
              className="icon-button"
              aria-label={`Move ${feed.label} up`}
              aria-disabled={i === 0}
              onClick={(e) => press(feed.key, i - 1, e.currentTarget)}
            >
              <ChevronDown size={20} style={{ rotate: '180deg' }} />
            </button>
            <button
              type="button"
              className="icon-button"
              aria-label={`Move ${feed.label} down`}
              aria-disabled={i === feeds.length - 1}
              onClick={(e) => press(feed.key, i + 1, e.currentTarget)}
            >
              <ChevronDown size={20} />
            </button>
          </li>
        ))}
      </ol>
      <p role="status" className="sr-only">
        {said}
      </p>
    </Modal>
  );
}
