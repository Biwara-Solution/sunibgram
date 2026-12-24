'use client';

import { useRef, useState } from 'react';
import { FileText } from '@/components/ui/icons';
import { useSaveEvent } from '@/hooks/useEvents';
import { useFacultyLocations } from '@/hooks/useFacultyLocations';
import { errorText } from '@/lib/errorText';
import type { EventDetail, EventItem, EventType } from '@/lib/services/events';
import { EventWindow } from './EventWindow';

const KINDS: { value: EventType; label: string; hint: string }[] = [
  { value: 'unofficial', label: 'Unofficial', hint: 'Made by students' },
  { value: 'official', label: 'Official', hint: 'Needs a document from the campus or faculty' },
];

interface EventFormProps {
  /** The event to change. Without it the window makes a new one. */
  event?: EventDetail;
  onSaved: (event: EventItem) => void;
  onClose: () => void;
}

/** Creates or changes an event on campus. */
export function EventForm({ event, onSaved, onClose }: EventFormProps) {
  const save = useSaveEvent(event?.id);
  const { data: campuses = [], isError: noCampuses, refetch } = useFacultyLocations(true);
  const all = campuses.find((campus) => campus.isAllRegions)?.id;
  const [type, setType] = useState<EventType>(event?.type ?? 'unofficial');
  // Undefined until the reader changes it.
  const [picked, setPicked] = useState<number[] | undefined>(event?.audience.map((campus) => campus.id));
  const chosen = picked ?? (all ? [all] : []);
  const file = useRef<HTMLInputElement>(null);
  const [document, setDocument] = useState<File>();
  const [problem, setProblem] = useState('');

  const isOfficial = type === 'official';
  const documentName = document?.name ?? event?.docs[0]?.name;
  const wasOpen = event?.status === 'approved';

  const toggle = (id: number) => {
    setProblem('');
    if (id === all) setPicked([id]);
    else setPicked(chosen.includes(id) ? chosen.filter((c) => c !== id) : [...chosen.filter((c) => c !== all), id]);
  };

  return (
    <EventWindow
      event={event}
      changed={type !== (event?.type ?? 'unofficial') || !!document || (event ? chosen.join() !== event.audience.map((c) => c.id).join() : !!picked)}
      ok={isOfficial ? 'Send for review' : event ? 'Save changes' : 'Create event'}
      note={isOfficial ? (wasOpen ? 'It is hidden until an admin checks it again.' : 'An admin checks it before it shows.') : undefined}
      error={
        problem ||
        (save.isError ? errorText(save.error, event ? 'Your changes were not saved. Try again.' : 'The event was not created. Try again.') : undefined)
      }
      busy={save.isPending}
      onSubmit={(basics) => {
        if (chosen.length === 0) return setProblem('Choose a campus.');
        if (isOfficial && !documentName) return setProblem('Attach the document first.');
        save.mutate(
          { ...basics, type, campuses: chosen, document },
          {
            onSuccess: (saved) => {
              onClose();
              onSaved(saved);
            },
          },
        );
      }}
      onClose={onClose}
      before={
        <fieldset className="choices">
          <legend>Kind of event</legend>
          {KINDS.map(({ value, label, hint }) => (
            <label key={value} className="choice">
              <input
                type="radio"
                name="type"
                checked={type === value}
                onChange={() => {
                  setType(value);
                  setProblem('');
                }}
              />
              <span>
                {label}
                <small>{hint}</small>
              </span>
            </label>
          ))}
        </fieldset>
      }
    >
      <fieldset className="choices">
        <legend>Campus</legend>
        <div className="campus-list">
          {campuses.map(({ id, name, isAllRegions }) => (
            <label key={id} className="choice">
              <input type="checkbox" checked={chosen.includes(id)} onChange={() => toggle(id)} />
              {isAllRegions ? 'All campuses' : name}
            </label>
          ))}
        </div>
        {noCampuses && (
          <p className="error-text">
            Couldn&apos;t load the campuses.{' '}
            <button type="button" className="link" onClick={() => void refetch()}>
              Try again
            </button>
          </p>
        )}
      </fieldset>
      <div className="event-document">
        <button type="button" className="button" onClick={() => file.current?.click()}>
          <FileText size={18} />
          {documentName ? 'Replace the document' : 'Attach a document'}
        </button>
        {documentName && <span className="truncate">{documentName}</span>}
        <input
          ref={file}
          type="file"
          hidden
          accept=".pdf,.doc,.docx"
          onChange={(e) => {
            setProblem('');
            setDocument(e.target.files?.[0] ?? document);
            e.target.value = '';
          }}
        />
      </div>
    </EventWindow>
  );
}
