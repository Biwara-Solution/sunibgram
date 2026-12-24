'use client';

import { useState } from 'react';
import { Ask } from '@/components/ui/Modal';
import { useJoinEvent } from '@/hooks/useEvents';
import type { EventItem } from '@/lib/services/events';
import { offWhile } from '@/lib/offWhile';

interface JoinButtonProps {
  event: EventItem;
  className?: string;
  label?: string;
}

export function JoinButton({ event, className = '', label = 'Join' }: JoinButtonProps) {
  const { id, title, is_joined: isJoined } = event;
  const join = useJoinEvent(id);
  const [asking, setAsking] = useState(false);
  return (
    <>
      <button
        type="button"
        className={`button ${isJoined ? '' : 'is-solid'} ${className}`}
        aria-label={isJoined ? `Going. Leave ${title}?` : `${label}: ${title}`}
        {...offWhile(join.isPending)}
        onClick={() => (isJoined ? setAsking(true) : join.mutate(true))}
      >
        {isJoined ? 'Going' : label}
      </button>
      {asking && (
        <Ask
          danger
          title="Not going any more?"
          text="The organiser sees one person fewer. You can join again."
          ok="Leave event"
          onOk={() => {
            join.mutate(false);
            setAsking(false);
          }}
          onClose={() => setAsking(false)}
        />
      )}
    </>
  );
}
