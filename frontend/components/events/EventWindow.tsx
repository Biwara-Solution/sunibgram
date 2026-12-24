'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { useState, type ReactNode } from 'react';
import { useForm } from 'react-hook-form';
import { z } from 'zod';
import { BannerField, type NewBanner } from '@/components/shared/BannerField';
import { FieldProblem, problemProps } from '@/components/shared/FieldProblem';
import { Ask, Modal } from '@/components/ui/Modal';
import { campusNow, toField } from '@/lib/eventTime';
import { offWhile } from '@/lib/offWhile';

const fields = z.object({
  title: z.string().trim().min(1, 'Add a title.').max(255, 'A title can have 255 characters at most.'),
  start: z.string().min(1, 'Add the start.'),
  end: z.string().min(1, 'Add the end.'),
  location: z.string().trim().max(255, 'A place can have 255 characters at most.'),
  description: z.string().trim().max(2000, 'This can have 2,000 characters at most.'),
});

const schema = fields.superRefine(({ start, end }, ctx) => {
  if (end <= start) ctx.addIssue({ code: 'custom', path: ['end'], message: 'Ends before it starts.' });
  else if (end < campusNow()) ctx.addIssue({ code: 'custom', path: ['end'], message: 'This time is over.' });
});

type Values = z.infer<typeof fields>;

export type EventBasics = Values & { banner?: File; clearBanner: boolean };

interface EventWindowProps {
  /** The event to change. Without it the window makes a new one. */
  event?: { title: string; description: string; location: string; start_time: string; end_time: string; banner_url?: string };
  /** Something outside the fields of this window changed. */
  changed?: boolean;
  /** On the button that sends. */
  ok: string;
  /** Beside that button. */
  note?: string;
  error?: string;
  busy: boolean;
  /** Fields above and below the ones that every event has. */
  before?: ReactNode;
  children?: ReactNode;
  onSubmit: (values: EventBasics) => void;
  onClose: () => void;
}

/** The window to create or change an event, on campus or in a community. */
export function EventWindow({ event, changed, ok, note, error, busy, before, children, onSubmit, onClose }: EventWindowProps) {
  const [banner, setBanner] = useState<NewBanner>();
  const [leaving, setLeaving] = useState(false);
  const {
    register,
    handleSubmit,
    formState: { errors, isDirty },
  } = useForm<Values>({
    resolver: zodResolver(schema),
    mode: 'onTouched',
    defaultValues: {
      title: event?.title ?? '',
      start: event ? toField(event.start_time) : '',
      end: event ? toField(event.end_time) : '',
      location: event?.location ?? '',
      description: event?.description ?? '',
    },
  });
  const isChanged = isDirty || !!banner || !!changed;

  return (
    <Modal
      title={event ? 'Edit event' : 'Create an event'}
      closeLabel="Cancel"
      width={480}
      onClose={() => (isChanged && !busy ? setLeaving(true) : onClose())}
      footer={
        <>
          {error ? (
            <p role="alert" className="error-text">
              {error}
            </p>
          ) : (
            note && <p className="compose-note">{note}</p>
          )}
          <button type="submit" form="event-form" className="button is-solid" style={{ marginLeft: 'auto' }} {...offWhile(!isChanged || busy)}>
            {ok}
          </button>
        </>
      }
    >
      <form
        id="event-form"
        className="edit-profile"
        noValidate
        onSubmit={handleSubmit((values) =>
          onSubmit({
            ...values,
            banner: banner && banner !== 'removed' ? banner.file : undefined,
            clearBanner: banner === 'removed',
          }),
        )}
      >
        {before}
        <label className="field">
          Title
          <input {...register('title')} {...problemProps('event-title', errors.title)} autoComplete="off" />
          <FieldProblem id="event-title" text={errors.title?.message} />
        </label>
        <div className="event-times">
          <label className="field">
            Starts
            <input type="datetime-local" {...register('start', { deps: ['end'] })} {...problemProps('event-start', errors.start)} />
            <FieldProblem id="event-start" text={errors.start?.message} />
          </label>
          <label className="field">
            Ends
            <input type="datetime-local" {...register('end')} {...problemProps('event-end', errors.end)} />
            <FieldProblem id="event-end" text={errors.end?.message} />
          </label>
        </div>
        <label className="field">
          Place
          <input
            {...register('location')}
            {...problemProps('event-place', errors.location)}
            placeholder="For example, Binus Anggrek, Room 412"
            autoComplete="off"
          />
          <FieldProblem id="event-place" text={errors.location?.message} />
        </label>
        <label className="field">
          Details
          <textarea
            {...register('description')}
            {...problemProps('event-details', errors.description)}
            rows={3}
            placeholder="What should people bring or know?"
          />
          <FieldProblem id="event-details" text={errors.description?.message} />
        </label>
        {children}
        <BannerField what="poster" saved={event?.banner_url} value={banner} onChange={setBanner} />
      </form>
      {leaving && (
        <Ask
          danger
          title={event ? 'Discard your changes?' : 'Discard this event?'}
          text={event ? 'They are not saved yet.' : 'It is not created yet.'}
          ok="Discard"
          onOk={onClose}
          onClose={() => setLeaving(false)}
        />
      )}
    </Modal>
  );
}
