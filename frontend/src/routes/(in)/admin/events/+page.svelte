<script lang="ts">
  import Head from '#lib/features/admin/Head.svelte';
  import Label from '#lib/features/admin/Label.svelte';
  import List from '#lib/features/admin/List.svelte';
  import { EVENT_STATUS, shortTime, statusTexts } from '#lib/features/admin/parts.ts';
  import { useAdminList } from '#lib/features/admin/useAdmin.svelte.ts';
  import { getEvents } from '#lib/features/admin/events/api.ts';
  import type { EventItem } from '#lib/features/events/event.ts';

  const list = useAdminList('events', getEvents);
</script>

{#snippet eventCell(e: EventItem)}
  <a href={`/admin/events/${e.id}`} class="adm-open">{e.title}</a>
  <small class="is-phone">{shortTime(e.start_time)}</small>
{/snippet}

{#snippet statusCell(e: EventItem)}
  <Label {...EVENT_STATUS[e.status]} />
{/snippet}

<Head title="Events" />
<List
  {list}
  name={['event', 'events']}
  search="Search events"
  filter={{ label: 'Status', options: statusTexts(EVENT_STATUS) }}
  rowKey={(e) => e.id}
  empty="New ones show here, oldest first."
  columns={[
    {
      title: 'Event',
      width: 32,
      cell: eventCell,
    },
    { title: 'Organiser', width: 24, wide: true, text: (e) => e.organiser.username },
    { title: 'Starts', width: 17, wide: true, text: (e) => shortTime(e.start_time) },
    { title: 'Kind', width: 12, wide: true, text: (e) => (e.type === 'official' ? 'Official' : 'Unofficial') },
    { title: 'Status', width: 15, cell: statusCell },
  ]}
/>
