<script lang="ts" module>
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useSaveEvent } from './useSaveEvent.svelte.ts';
  import { useFacultyLocations } from '#lib/features/people/faculty/useFacultyLocations.svelte.ts';
  import type { EventDetail, EventItem, EventType } from '#lib/features/events/event.ts';
  import EventWindow from '#lib/features/events/EventWindow.svelte';

  const KINDS: { value: EventType; label: string; hint: string }[] = [
    { value: 'unofficial', label: 'Unofficial', hint: 'Made by students' },
    { value: 'official', label: 'Official', hint: 'Needs a document from the campus or faculty' },
  ];
</script>

<script lang="ts">
  import { untrack } from 'svelte';
  import Problem from '#lib/ui/state/Problem.svelte';

  interface EventFormProps {
    /** The event to change. Without it the window makes a new one. */
    event?: EventDetail;
    onSaved: (event: EventItem) => void;
    onClose: () => void;
  }
  /** Creates or changes an event on campus. */
  let { event, onSaved, onClose }: EventFormProps = $props();
  const save = useSaveEvent(() => event?.id);
  const facultyLocationsResult = useFacultyLocations(() => true);
  const { data: campuses = [], isError: noCampuses, refetch } = $derived(facultyLocationsResult);
  const all = $derived(campuses.find((campus) => campus.isAllRegions)?.id);
  let type = $state<EventType>(untrack(() => event?.type ?? 'unofficial'));
  // Undefined until the reader changes it.
  let picked = $state<number[] | undefined>(untrack(() => event?.audience.map((campus) => campus.id)));
  const chosen = $derived(picked ?? (all ? [all] : []));
  let file = $state<HTMLInputElement>();
  let attached = $state<File>();
  let problem = $state('');
  const isOfficial = $derived(type === 'official');
  const documentName = $derived(attached?.name ?? event?.docs[0]?.name);
  const wasOpen = $derived(event?.status === 'approved');
  const toggle = (id: number) => {
    problem = '';
    if (id === all) picked = [id];
    else picked = chosen.includes(id) ? chosen.filter((c) => c !== id) : [...chosen.filter((c) => c !== all), id];
  };
</script>

<EventWindow
  {event}
  changed={type !== (event?.type ?? 'unofficial') ||
    !!attached ||
    (event ? chosen.join() !== event.audience.map((c) => c.id).join() : !!picked)}
  ok={isOfficial ? 'Send for review' : event ? 'Save changes' : 'Create event'}
  note={isOfficial
    ? wasOpen
      ? 'It is hidden until an admin checks it again.'
      : 'An admin checks it before it shows.'
    : undefined}
  error={problem ||
    (save.isError
      ? errorText(
          save.error,
          event ? 'Your changes were not saved. Try again.' : 'The event was not created. Try again.',
        )
      : undefined)}
  busy={save.isPending}
  onSubmit={(basics) => {
    if (chosen.length === 0 || (isOfficial && !documentName)) {
      problem = chosen.length === 0 ? 'Choose a campus.' : 'Attach the document first.';
      return;
    }
    save.mutate(
      { ...basics, type, campuses: chosen, document: attached },
      {
        onSuccess: (saved) => {
          onClose();
          onSaved(saved);
        },
      },
    );
  }}
  {onClose}
>
  {#snippet before()}
    <fieldset class="choices">
      <legend>Kind of event</legend>
      {#each KINDS as { value, label, hint } (value)}
        <label class="choice">
          <input
            type="radio"
            name="type"
            checked={type === value}
            onchange={() => {
              type = value;
              problem = '';
            }}
          />
          <span>
            {label}
            <small>{hint}</small>
          </span>
        </label>
      {/each}
    </fieldset>
  {/snippet}
  <fieldset class="choices">
    <legend>Campus</legend>
    <div class="campus-list">
      {#each campuses as { id, name, isAllRegions } (id)}
        <label class="choice">
          <input type="checkbox" checked={chosen.includes(id)} onchange={() => toggle(id)} />
          {isAllRegions ? 'All campuses' : name}
        </label>
      {/each}
    </div>
    {#if noCampuses}
      <Problem retry={() => void refetch()}>
        Couldn't load the campuses.
      </Problem>
    {/if}
  </fieldset>
  <div class="event-document">
    <button type="button" class="button" onclick={() => file?.click()}>
      <Icon name="FileText" size={18} />
      {documentName ? 'Replace the document' : 'Attach a document'}
    </button>
    {#if documentName}
      <span class="truncate">{documentName}</span>
    {/if}
    <input
      bind:this={file}
      type="file"
      hidden
      accept=".pdf,.doc,.docx"
      onchange={(e) => {
        problem = '';
        attached = e.currentTarget.files?.[0] ?? attached;
        e.currentTarget.value = '';
      }}
    />
  </div>
</EventWindow>
