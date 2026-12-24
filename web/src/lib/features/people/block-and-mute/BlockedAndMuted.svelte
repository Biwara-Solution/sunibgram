<script lang="ts">
  import { page } from '$app/state';
  import People from './People.svelte';
  import { LISTS, type Kind } from './blockedAndMuted.ts';

  const kind: Kind = $derived(page.url.searchParams.get('tab') === 'muted' ? 'mute' : 'block');
</script>

<nav class="tabs" aria-label="Blocked and muted">
  {#each Object.keys(LISTS) as Kind[] as id (id)}
    <a
      data-sveltekit-replacestate
      data-sveltekit-noscroll
      href={LISTS[id].href}
      aria-current={kind === id ? 'page' : undefined}
    >
      {LISTS[id].tab}
    </a>
  {/each}
</nav>
{#key kind}
  <People {kind} />
{/key}
