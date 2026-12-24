'use client';

import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { toast } from 'sonner';
import { PickPeople, type Person } from '@/components/chat/PickPeople';
import { Modal } from '@/components/ui/Modal';
import { clock, longDay } from '@/lib/eventTime';
import { createPrivateRoom, sendMessage } from '@/lib/services/chat';
import type { EventItem } from '@/lib/services/events';
import { useAuthStore } from '@/stores/authStore';
import { offWhile } from '@/lib/offWhile';

/** Sends the event to people in a message. */
export function InviteWindow({ event, onClose }: { event: EventItem; onClose: () => void }) {
  const token = useAuthStore((s) => s.token);
  const queryClient = useQueryClient();
  const [chosen, setChosen] = useState<Person[]>([]);

  const invite = useMutation({
    mutationFn: async () => {
      const text = `${event.title}\n${longDay(event.start_time)}, ${clock(event.start_time)}\n${window.location.origin}/events/${event.id}`;
      const missed: Person[] = [];
      for (const person of chosen) {
        try {
          const { room_id } = await createPrivateRoom(person.id, token!);
          await sendMessage(room_id, text, [], token!);
        } catch {
          missed.push(person);
        }
      }
      return missed;
    },
    onSuccess: (missed) => {
      void queryClient.invalidateQueries({ queryKey: ['chat', 'rooms', 'list'] });
      // Those who did not get it stay chosen, so nobody gets it twice.
      setChosen(missed);
      if (missed.length > 0) return;
      toast('Invited');
      onClose();
    },
  });
  const missed = invite.data?.map((person) => person.username).join(', ');

  return (
    <Modal
      title="Invite people"
      width={460}
      onClose={onClose}
      footer={
        <>
          {missed && (
            <p role="alert" className="error-text">
              Couldn&apos;t send it to {missed}.
            </p>
          )}
          <button
            type="button"
            className="button is-solid"
            style={{ marginLeft: 'auto' }}
            {...offWhile(chosen.length === 0 || invite.isPending)}
            onClick={() => invite.mutate()}
          >
            {invite.isPending ? 'Sending' : missed ? 'Send again' : 'Send invitation'}
          </button>
        </>
      }
    >
      <PickPeople chosen={chosen} onChange={setChosen} leaveOut={[event.organiser.user_id]} />
    </Modal>
  );
}
