<script lang="ts" module>
  import { page } from '$app/state';
  import Card from '#lib/features/admin/Card.svelte';
  import Failed from '#lib/features/admin/Failed.svelte';
  import Head from '#lib/features/admin/Head.svelte';
  import Label from '#lib/features/admin/Label.svelte';
  import Loading from '#lib/features/admin/Loading.svelte';
  import { EVENT_STATUS, exactTime } from '#lib/features/admin/parts.ts';
  import { useAdminQuery } from '#lib/features/admin/useAdmin.svelte.ts';
  import { getEventToReview } from '#lib/features/admin/events/api.ts';
  import Decision from '#lib/features/admin/events/Decision.svelte';

  const PARENT = { href: '/admin/events', label: 'Events' };
</script>

<script lang="ts">
  const adminQueryResult = useAdminQuery(
    () => ['event', page.params.id!],
    (token) => getEventToReview(page.params.id!, token),
  );
  const { data: event, error, isError, refetch } = $derived(adminQueryResult);
  const notes = $derived(event?.notes ?? []);
</script>

{#snippet organiserCell()}
  <a href={`/profile/${event!.organiser.user_id}`} class="adm-open">{event!.organiser.username}</a>
{/snippet}

{#if !event}
  <Head title="Event" parent={PARENT} />
  {#if isError}
    <div class="adm-frame">
      <Failed title="Couldn't load the event" {error} retry={() => void refetch()} />
    </div>
  {:else}
    <Loading name="the event" />
  {/if}
{:else}
  <Head title={event.title} parent={PARENT}>
    {#snippet label()}
      <Label {...EVENT_STATUS[event.status]} />
    {/snippet}
  </Head>
  <div class="adm-columns">
    <div>
      <Card
        title="Details"
        facts={[
          ['Organiser', organiserCell],
          ['Starts', exactTime(event.start_time)],
          ['Ends', exactTime(event.end_time)],
          ['Place', event.location],
          ['For', event.audience.map((a) => a.name).join(', ') || 'Everyone'],
          ['Kind', event.type === 'official' ? 'Official' : 'Unofficial'],
        ]}
      />
      <Card title="Description">
        {#if event.banner_url}
          <img src={event.banner_url} alt={`Banner of ${event.title}`} width={1200} height={400} class="adm-banner" />
        {/if}
        <p class="adm-quote">{event.description}</p>
      </Card>
      {#if event.docs.length > 0}
        <Card title="Files">
          <dl>
            {#each event.docs as doc (doc.url)}
              <div>
                <dt>{doc.name}</dt>
                <dd>
                  <a href={doc.url} target="_blank" rel="noreferrer" class="button is-small">
                    Open<span class="sr-only"> {doc.name} in a new tab</span>
                  </a>
                </dd>
              </div>
            {/each}
          </dl>
        </Card>
      {/if}
    </div>
    <div>
      <Card title="Your decision">
        {#key event.id}
          <Decision {event} />
        {/key}
      </Card>
      {#if notes.length > 0}
        <Card title="Earlier notes">
          {#each notes as n (n.revision_number)}
            <div class="adm-quote">
              <p>{n.notes}</p>
              <small>
                {n.admin_name}, {exactTime(n.created_at)}
              </small>
            </div>
          {/each}
        </Card>
      {/if}
    </div>
  </div>
{/if}
