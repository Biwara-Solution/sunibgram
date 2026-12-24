<script lang="ts">
  import { createForm } from '@tanstack/svelte-form';
  import { untrack, type Snippet } from 'svelte';
  import { focusWrong, problemOf, textProps } from '#lib/components/auth/form.ts';
  import BannerField from '#lib/components/shared/BannerField.svelte';
  import FieldProblem from '#lib/components/shared/FieldProblem.svelte';
  import type { NewBanner } from '#lib/components/shared/bannerField.ts';
  import { problemProps } from '#lib/components/shared/fieldProblem.ts';
  import Ask from '#lib/components/ui/Ask.svelte';
  import Modal from '#lib/components/ui/Modal.svelte';
  import Problem from '#lib/components/ui/Problem.svelte';
  import { toField } from '#lib/eventTime.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import { rules, endProblem, type Values, type EventBasics } from './eventWindow.ts';

  interface EventWindowProps {
    /** The event to change. Without it the window makes a new one. */
    event?: {
      title: string;
      description: string;
      location: string;
      start_time: string;
      end_time: string;
      banner_url?: string;
    };
    /** Something outside the fields of this window changed. */
    changed?: boolean;
    /** On the button that sends. */
    ok: string;
    /** Beside that button. */
    note?: string;
    error?: string;
    busy: boolean;
    /** Fields above and below the ones that every event has. */
    before?: Snippet;
    children?: Snippet;
    onSubmit: (values: EventBasics) => void;
    onClose: () => void;
  }
  /** The window to create or change an event, on campus or in a community. */
  let { event, changed, ok, note, error, busy, before, children, onSubmit, onClose }: EventWindowProps = $props();
  let banner = $state<NewBanner>();
  let leaving = $state(false);
  let element: HTMLFormElement;
  // What the event was when the window opened.
  const saved: Values = untrack(() => ({
    title: event?.title ?? '',
    start: event ? toField(event.start_time) : '',
    end: event ? toField(event.end_time) : '',
    location: event?.location ?? '',
    description: event?.description ?? '',
  }));
  const form = createForm(() => ({
    defaultValues: saved,
    canSubmitWhenInvalid: true,
    onSubmitInvalid: () => void focusWrong(element),
    onSubmit: ({ value }) =>
      onSubmit({
        title: value.title.trim(),
        start: value.start,
        end: value.end,
        location: value.location.trim(),
        description: value.description.trim(),
        banner: banner && banner !== 'removed' ? banner.file : undefined,
        clearBanner: banner === 'removed',
      }),
  }));
  const values = form.useSelector((state) => state.values);
  const sent = form.useSelector((state) => state.submissionAttempts > 0);
  const isChanged = $derived(JSON.stringify(values.current) !== JSON.stringify(saved) || !!banner || !!changed);
</script>

<Modal
  title={event ? 'Edit event' : 'Create an event'}
  closeLabel="Cancel"
  width={480}
  onClose={() => (isChanged && !busy ? (leaving = true) : onClose())}
>
  {#snippet footer()}
    {#if error}
      <Problem>
        {error}
      </Problem>
    {:else if note}
      <p class="compose-note">{note}</p>
    {/if}
    <button
      type="submit"
      form="event-form"
      class="button is-solid"
      style:margin-left="auto"
      {...offWhile(!isChanged || busy)}
    >
      {ok}
    </button>
  {/snippet}
  <form
    bind:this={element}
    id="event-form"
    class="edit-profile"
    novalidate
    onsubmit={(e) => {
      e.preventDefault();
      void form.handleSubmit();
    }}
  >
    {@render before?.()}
    <form.Field name="title" validators={{ onChange: rules.title }}>
      {#snippet children(field)}
        {const wrong = $derived(problemOf(field, sent.current))}
        <label class="field">
          Title
          <input
            autocomplete="off"
            {...textProps(field)}
            {...problemProps('event-title', wrong)}
          />
          <FieldProblem id="event-title" text={wrong} />
        </label>
      {/snippet}
    </form.Field>
    <div class="event-times">
    <form.Field name="start" validators={{ onChange: rules.start }}>
      {#snippet children(field)}
        {const wrong = $derived(problemOf(field, sent.current))}
        <label class="field">
          Starts
          <input
            type="datetime-local"
            {...textProps(field)}
            {...problemProps('event-start', wrong)}
          />
          <FieldProblem id="event-start" text={wrong} />
        </label>
      {/snippet}
    </form.Field>
    <form.Field name="end" validators={{ onChangeListenTo: ['start'], onChange: ({ value, fieldApi }) => endProblem(value, fieldApi.form.getFieldValue('start')) }}>
      {#snippet children(field)}
        {const wrong = $derived(problemOf(field, sent.current))}
        <label class="field">
          Ends
          <input
            type="datetime-local"
            {...textProps(field)}
            {...problemProps('event-end', wrong)}
          />
          <FieldProblem id="event-end" text={wrong} />
        </label>
      {/snippet}
    </form.Field>
    </div>
    <form.Field name="location" validators={{ onChange: rules.location }}>
      {#snippet children(field)}
        {const wrong = $derived(problemOf(field, sent.current))}
        <label class="field">
          Place
          <input
            placeholder="For example, Binus Anggrek, Room 412"
            autocomplete="off"
            {...textProps(field)}
            {...problemProps('event-place', wrong)}
          />
          <FieldProblem id="event-place" text={wrong} />
        </label>
      {/snippet}
    </form.Field>
    <form.Field name="description" validators={{ onChange: rules.description }}>
      {#snippet children(field)}
        {const wrong = $derived(problemOf(field, sent.current))}
        <label class="field">
          Details
          <textarea
            {...textProps(field)}
            {...problemProps('event-details', wrong)}
            rows={3}
            placeholder="What should people bring or know?"></textarea>
          <FieldProblem id="event-details" text={wrong} />
        </label>
      {/snippet}
    </form.Field>
    {@render children?.()}
    <BannerField what="poster" saved={event?.banner_url} value={banner} onChange={(value) => (banner = value)} />
  </form>
  {#if leaving}
    <Ask
      danger
      title={event ? 'Discard your changes?' : 'Discard this event?'}
      text={event ? 'They are not saved yet.' : 'It is not created yet.'}
      ok="Discard"
      onOk={onClose}
      onClose={() => (leaving = false)}
    />
  {/if}
</Modal>
