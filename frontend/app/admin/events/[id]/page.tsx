'use client';

import Link from 'next/link';
import { useParams, useRouter } from 'next/navigation';
import { useRef, useState } from 'react';
import { toast } from 'sonner';
import { Card, EVENT_STATUS, exactTime, Failed, Head, Label, Loading } from '@/components/admin/parts';
import { FieldProblem, problemProps } from '@/components/shared/FieldProblem';
import { useAdminAction, useAdminQuery } from '@/hooks/useAdmin';
import { errorText } from '@/lib/errorText';
import { answerEvent, getEventToReview, type EventAnswer, type EventToReview } from '@/lib/services/admin';
import { offWhile } from '@/lib/offWhile';

const NOTE_MAX = 1000;
const DONE = { approve: 'Event approved', decline: 'Event declined', revision: 'The organiser got your note' };

function Decision({ event }: { event: EventToReview }) {
  const router = useRouter();
  const field = useRef<HTMLTextAreaElement>(null);
  const [note, setNote] = useState('');
  const [problem, setProblem] = useState<string>();
  const answer = useAdminAction((kind: EventAnswer, token) => answerEvent(event.id, kind, note.trim(), token), { quiet: true });
  const isWaiting = event.status === 'pending';

  if (!isWaiting && event.status !== 'approved') {
    return (
      <p className="adm-quote">
        {event.status === 'revision' ? 'The organiser has to change the event first. Then it comes back here.' : 'Nothing to decide here any more.'}
      </p>
    );
  }

  const send = (kind: EventAnswer) => {
    if (kind !== 'approve' && !note.trim()) {
      setProblem('Write a note first.');
      field.current?.focus();
      return;
    }
    answer.mutate(kind, {
      onSuccess: () => {
        toast(DONE[kind]);
        router.push('/admin/events');
      },
      onError: (error) => setProblem(errorText(error, "Couldn't save. Try again.")),
    });
  };

  return (
    <div className="adm-decision">
      <label className="field">
        Note to the organiser
        <textarea
          ref={field}
          value={note}
          rows={4}
          maxLength={NOTE_MAX}
          placeholder={isWaiting ? 'Needed when you decline or ask for changes' : 'What has to change. Students cannot see the event until then.'}
          onChange={(e) => {
            setNote(e.target.value);
            setProblem(undefined);
          }}
          {...problemProps('note-problem', problem)}
        />
        <FieldProblem id="note-problem" text={problem} />
      </label>
      <div className="adm-buttons">
        {isWaiting && (
          <button type="button" className="button is-danger" {...offWhile(answer.isPending)} onClick={() => send('decline')}>
            Decline
          </button>
        )}
        <button type="button" className="button" {...offWhile(answer.isPending)} onClick={() => send('revision')}>
          Ask for changes
        </button>
        {isWaiting && (
          <button type="button" className="button is-solid" {...offWhile(answer.isPending)} onClick={() => send('approve')}>
            Approve
          </button>
        )}
      </div>
    </div>
  );
}

const PARENT = { href: '/admin/events', label: 'Events' };

export default function AdminEventPage() {
  const { id } = useParams<{ id: string }>();
  const { data: event, error, isError, refetch } = useAdminQuery(['event', id], (token) => getEventToReview(id, token));

  if (!event) {
    return (
      <>
        <Head title="Event" parent={PARENT} />
        {isError ? (
          <div className="adm-frame">
            <Failed title="Couldn't load the event" error={error} retry={() => void refetch()} />
          </div>
        ) : (
          <Loading name="the event" />
        )}
      </>
    );
  }

  const notes = event.notes ?? [];
  return (
    <>
      <Head title={event.title} parent={PARENT} label={<Label {...EVENT_STATUS[event.status]} />} />
      <div className="adm-columns">
        <div>
          <Card
            title="Details"
            facts={[
              [
                'Organiser',
                <Link key="organiser" href={`/profile/${event.organiser.user_id}`} className="adm-open">
                  {event.organiser.username}
                </Link>,
              ],
              ['Starts', exactTime(event.start_time)],
              ['Ends', exactTime(event.end_time)],
              ['Place', event.location],
              ['For', event.audience.map((a) => a.name).join(', ') || 'Everyone'],
              ['Kind', event.type === 'official' ? 'Official' : 'Unofficial'],
            ]}
          />
          <Card title="Description">
            {event.banner_url && (
              // eslint-disable-next-line @next/next/no-img-element
              <img src={event.banner_url} alt={`Banner of ${event.title}`} width={1200} height={400} className="adm-banner" />
            )}
            <p className="adm-quote">{event.description}</p>
          </Card>
          {event.docs.length > 0 && (
            <Card
              title="Files"
              facts={event.docs.map((doc) => [
                doc.name,
                <a key={doc.url} href={doc.url} target="_blank" rel="noreferrer" className="button is-small">
                  Open<span className="sr-only"> {doc.name} in a new tab</span>
                </a>,
              ])}
            />
          )}
        </div>
        <div>
          <Card title="Your decision">
            <Decision event={event} />
          </Card>
          {notes.length > 0 && (
            <Card title="Earlier notes">
              {notes.map((n) => (
                <div key={n.revision_number} className="adm-quote">
                  <p>{n.notes}</p>
                  <small>
                    {n.admin_name}, {exactTime(n.created_at)}
                  </small>
                </div>
              ))}
            </Card>
          )}
        </div>
      </div>
    </>
  );
}
