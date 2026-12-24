'use client';

import { useState } from 'react';
import { Modal } from '@/components/ui/Modal';
import { useCreateGroupRoom, useCreatePrivateRoom } from '@/hooks/chat/useCreateChatRoom';
import { errorText } from '@/lib/errorText';
import { PickPeople, type Person } from './PickPeople';
import { offWhile } from '@/lib/offWhile';

export const GROUP_NAME_MAX = 100;

/** One person opens the conversation with them, more people start a group. */
export function NewMessage({ onClose, onOpen }: { onClose: () => void; onOpen: (roomId: number) => void }) {
  const [chosen, setChosen] = useState<Person[]>([]);
  const [name, setName] = useState('');
  const single = useCreatePrivateRoom();
  const group = useCreateGroupRoom();
  const isGroup = chosen.length > 1;
  const names = chosen.map((p) => p.username).join(', ').slice(0, GROUP_NAME_MAX);
  const error = single.error ?? group.error;

  const start = () => {
    single.reset();
    group.reset();
    const done = { onSuccess: ({ room_id }: { room_id: number }) => onOpen(room_id) };
    if (isGroup) group.mutate({ name: name.trim() || names, memberIds: chosen.map((p) => p.id) }, done);
    else single.mutate(chosen[0].id, done);
  };

  return (
    <Modal
      title="New message"
      width={460}
      onClose={onClose}
      footer={
        <form
          className="pick-foot"
          onSubmit={(e) => {
            e.preventDefault();
            start();
          }}
        >
          {isGroup && (
            <label className="field">
              Group name
              <input value={name} maxLength={GROUP_NAME_MAX} placeholder={names} onChange={(e) => setName(e.target.value)} />
            </label>
          )}
          {error && (
            <p role="alert" className="error-text">
              {errorText(error, isGroup ? "Couldn't start the group. Try again." : "Couldn't open the conversation.")}
            </p>
          )}
          <button
            type="submit"
            className="button is-solid"
            {...offWhile(chosen.length === 0 || single.isPending || group.isPending)}
          >
            {isGroup ? `Start group with ${chosen.length} people` : chosen[0] ? `Write to ${chosen[0].username}` : 'Choose someone'}
          </button>
        </form>
      }
    >
      <PickPeople chosen={chosen} onChange={setChosen} />
    </Modal>
  );
}
