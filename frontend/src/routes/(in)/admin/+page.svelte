<script lang="ts" module>
  import { toast } from 'svelte-sonner';
  import Failed from '#lib/features/admin/Failed.svelte';
  import Head from '#lib/features/admin/Head.svelte';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useAdminAction, useAdminQuery } from '#lib/features/admin/useAdmin.svelte.ts';
  import { clearCopies, getOverview, type Overview } from '#lib/features/admin/overview/api.ts';

  const WAITING: { key: keyof Overview; title: string; text: string; href: string; button: string }[] = [
    {
      key: 'open_reports',
      title: 'Reports to check',
      text: 'Posts and people that students reported',
      href: '/admin/reports?filter=pending',
      button: 'Check reports',
    },
    {
      key: 'pending_events',
      title: 'Events to review',
      text: 'Hidden from students until you decide',
      href: '/admin/events?filter=pending',
      button: 'Review events',
    },
    {
      key: 'open_feedback',
      title: 'Feedback to read',
      text: 'Bugs and requests',
      href: '/admin/feedback?filter=open',
      button: 'Read feedback',
    },
  ];

  const IN_THE_APP: { key: keyof Overview; title: string; text: string }[] = [
    { key: 'accounts', title: 'Accounts', text: 'Verified @binus.ac.id addresses' },
    { key: 'communities', title: 'Communities', text: 'Public and private' },
    { key: 'upcoming_events', title: 'Events coming up', text: 'Approved, not over yet' },
  ];
</script>

<script lang="ts">
  const adminQueryResult = useAdminQuery(() => ['overview'], getOverview);
  const { data, error, isError, refetch } = $derived(adminQueryResult);
  let asking = $state(false);
  const clear = useAdminAction(
    (_: void, token) => clearCopies(token),
    { quiet: true },
  );
</script>

{#snippet number(key: keyof Overview)}
  {#if data}
    {data[key].toLocaleString('en')}
  {:else}
    <span class="bone" style:width="40px" style:height="20px" aria-label="Loading" role="img"></span>
  {/if}
{/snippet}

<Head title="Overview" />
{#if isError && !data}
  <div class="adm-frame">
    <Failed title="Couldn't load the numbers" {error} retry={() => void refetch()} />
  </div>
{:else}
  <section class="adm-section">
    <h2>
      Waiting for you <small>Oldest first</small>
    </h2>
    <ul class="adm-frame">
      {#each WAITING as { key, title, text, href, button } (key)}
        <li class="adm-waiting">
          <b class="adm-number">{@render number(key)}</b>
          <div>
            <h3>{title}</h3>
            <p>{text}</p>
          </div>
          <a {href} class="button">{button}</a>
        </li>
      {/each}
    </ul>
  </section>
  <section class="adm-section">
    <h2>In the app</h2>
    <ul class="adm-numbers">
      {#each IN_THE_APP as { key, title, text } (key)}
        <li class="adm-frame">
          <h3>{title}</h3>
          <b class="adm-number">{@render number(key)}</b>
          <p>{text}</p>
        </li>
      {/each}
    </ul>
  </section>
{/if}
<section class="adm-section">
  <h2>Upkeep</h2>
  <div class="adm-frame adm-waiting">
    <div>
      <h3>Clear saved copies</h3>
      <p>Use it when a page still shows old data. The app is slower for a minute after.</p>
    </div>
    <button type="button" class="button" onclick={() => (asking = true)}>Clear copies</button>
  </div>
</section>
{#if asking}
  <Ask
    title="Clear all saved copies?"
    text="The app is slower for about a minute."
    ok="Clear copies"
    busy={clear.isPending}
    error={clear.isError ? errorText(clear.error, "Couldn't clear them. Try again.") : undefined}
    onOk={() =>
      clear.mutate(undefined, {
        onSuccess: () => {
          asking = false;
          toast('Copies cleared');
        },
      })}
    onClose={() => {
      asking = false;
      clear.reset();
    }}
  />
{/if}
