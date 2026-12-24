'use client';

import { useState } from 'react';
import { PickPeople, type Person } from '@/components/chat/PickPeople';
import { EventWindow } from '@/components/events/EventWindow';
import { Users } from '@/components/ui/icons';
import { Modal } from '@/components/ui/Modal';
import { useSaveCommunityEvent } from '@/hooks/useCommunityEvents';
import { errorText } from '@/lib/errorText';
import type { Community } from '@/lib/services/communities';
import type { CommunityEvent } from '@/lib/services/communityEvents';

interface CommunityEventFormProps {
  community: Pick<Community, 'community_id' | 'visibility'>;
  /** The event to change. Without it the window makes a new one. */
  event?: CommunityEvent;
  onSaved: (event: CommunityEvent) => void;
  onClose: () => void;
}

/** Creates or changes an event for the people that an admin invites. */
export function CommunityEventForm({ community, event, onSaved, onClose }: CommunityEventFormProps) {
  const { community_id: communityId, visibility } = community;
  const save = useSaveCommunityEvent(communityId, event?.id);
  const [invited, setInvited] = useState<Person[]>(() =>
    (event?.invitees ?? []).map((p) => ({ id: p.user_id, username: p.username, avatarUrl: p.avatar_url })),
  );
  const [picking, setPicking] = useState(false);
  const ids = invited.map((person) => person.id);
  const before = event?.invitees.map((person) => person.user_id) ?? [];

  return (
    <>
      <EventWindow
        event={event}
        changed={ids.length !== before.length || ids.some((id) => !before.includes(id))}
        ok={event ? 'Save changes' : 'Create event'}
        note={invited.length === 0 ? 'Without invited people, only admins see it.' : undefined}
        error={
          save.isError
            ? errorText(save.error, event ? 'Your changes were not saved. Try again.' : 'The event was not created. Try again.')
            : undefined
        }
        busy={save.isPending}
        onSubmit={(basics) =>
          save.mutate(
            { ...basics, invited: ids },
            {
              onSuccess: (saved) => {
                onClose();
                onSaved(saved);
              },
            },
          )
        }
        onClose={onClose}
      >
        <div className="event-document">
          <button type="button" className="button" onClick={() => setPicking(true)}>
            <Users size={18} />
            {invited.length ? 'Change invited people' : 'Invite people'}
          </button>
          {invited.length > 0 && <span className="truncate">{invited.map((person) => person.username).join(', ')}</span>}
        </div>
      </EventWindow>
      {picking && (
        <Modal
          title="Invite people"
          width={460}
          onClose={() => setPicking(false)}
          footer={
            <button type="button" className="button is-solid" style={{ marginLeft: 'auto' }} onClick={() => setPicking(false)}>
              Done
            </button>
          }
        >
          <PickPeople chosen={invited} onChange={setInvited} community={{ id: communityId, isPrivate: visibility === 'PRIVATE' }} />
        </Modal>
      )}
    </>
  );
}
