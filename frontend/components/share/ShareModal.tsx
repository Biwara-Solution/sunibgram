'use client';

import { useState } from 'react';
import { toast } from 'sonner';
import { Check, Link2, Search } from '@/components/ui/icons';
import { Modal } from '@/components/ui/Modal';
import { Avatar } from '@/components/shared/Avatar';
import { useChatRooms } from '@/hooks/chat/useChatRooms';
import { useSearchShareUsers } from '@/hooks/useSearchShareUsers';
import { useCopyLink, useShareViaChat } from '@/hooks/useShareThread';
import type { ShareUser } from '@/lib/services/share';
import { offWhile } from '@/lib/offWhile';

/** The server takes no more in one go. */
const MAX_PEOPLE = 20;

/** Starts with the people the reader talks to, because a post usually goes to one of them. */
export function ShareModal({ postId, onClose }: { postId: number; onClose: () => void }) {
  const [query, setQuery] = useState('');
  const [chosen, setChosen] = useState<ShareUser[]>([]);
  const { data: rooms, isLoading: roomsLoading, isError: roomsFailed, refetch: loadRooms } = useChatRooms();
  const search = useSearchShareUsers(query);
  const send = useShareViaChat();
  const copyLink = useCopyLink(postId);

  const searching = query.trim().length > 0;
  const people = searching ? (search.data ?? []) : (rooms ?? []).flatMap((room) => room.other_user ?? []);
  const shown = [...chosen, ...people.filter((p) => !chosen.some((c) => c.user_id === p.user_id))];
  const loading = searching ? search.isLoading : roomsLoading;
  const failed = searching ? search.isError : roomsFailed && !rooms;

  const full = chosen.length >= MAX_PEOPLE;
  const toggle = (person: ShareUser) =>
    setChosen((list) => {
      if (list.some((p) => p.user_id === person.user_id)) return list.filter((p) => p.user_id !== person.user_id);
      return list.length >= MAX_PEOPLE ? list : [...list, person];
    });

  return (
    <Modal
      title="Send to"
      width={460}
      onClose={onClose}
      footer={
        <>
          <button
            type="button"
            className="button"
            onClick={() => {
              onClose();
              void copyLink();
            }}
          >
            <Link2 size={18} /> Copy link
          </button>
          <button
            type="button"
            className="button is-solid"
            style={{ marginLeft: 'auto' }}
            {...offWhile(chosen.length === 0 || send.isPending)}
            onClick={() =>
              send.mutate(
                { threadId: postId, userIds: chosen.map((p) => p.user_id) },
                {
                  onSuccess: () => {
                    toast('Sent');
                    onClose();
                  },
                },
              )
            }
          >
            Send
          </button>
        </>
      }
    >
      <div style={{ padding: 16 }}>
        <label className="search-field">
          <Search size={19} />
          <input
            type="search"
            aria-label="Search people"
            placeholder="Search people"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
        </label>
        {full && (
          <p role="status" className="part-note">
            You can send to {MAX_PEOPLE} people at a time.
          </p>
        )}
        {send.isError && (
          <p role="alert" className="error-text">
            Couldn&apos;t send the post. Try again.
          </p>
        )}
        <div className="send-to">
          {shown.map((person) => {
            const on = chosen.some((p) => p.user_id === person.user_id);
            return (
              <button key={person.user_id} type="button" aria-pressed={on} onClick={() => toggle(person)}>
                <span style={{ position: 'relative' }}>
                  <Avatar username={person.username} avatarUrl={person.avatar_url} size={56} />
                  {on && (
                    <span className="send-to-check">
                      <Check size={14} strokeWidth={3} />
                    </span>
                  )}
                </span>
                <span className="truncate" style={{ maxWidth: '100%' }}>
                  {person.username}
                </span>
              </button>
            );
          })}
        </div>
        {failed && (
          <p role="alert" className="error-text">
            Couldn&apos;t load people.{' '}
            <button type="button" className="link" onClick={() => void (searching ? search.refetch() : loadRooms())}>
              Try again
            </button>
          </p>
        )}
        {!failed && shown.length === 0 && (
          <p style={{ padding: '20px 0', textAlign: 'center', color: 'var(--sec)' }}>
            {loading ? 'Loading people' : searching ? 'No one with that name' : 'Search for someone to send this to'}
          </p>
        )}
      </div>
    </Modal>
  );
}
