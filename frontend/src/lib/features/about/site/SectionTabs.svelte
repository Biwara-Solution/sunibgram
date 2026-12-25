<script lang="ts">
  import Icon from '#lib/ui/icon/Icon.svelte';
  import type { IconName } from '#lib/ui/icon/icons.ts';
  import { partOnScreen } from './partOnScreen.svelte.ts';

  /** The parts of a page, in a bar that stays under the header. The part on the screen is marked. */
  let { label, tabs }: { label: string; tabs: { id: string; name: string; icon?: IconName }[] } = $props();
  const part = partOnScreen(() => tabs.map((tab) => tab.id));
  let bar: HTMLElement;

  // On a phone the bar is wider than the screen, and the marked one has to be in sight.
  $effect(() => {
    const link = part.now && bar.querySelector<HTMLElement>(`[href="#${part.now}"]`);
    if (link) bar.scrollLeft = link.offsetLeft - (bar.clientWidth - link.offsetWidth) / 2;
  });
</script>

<nav class="about-tabs" aria-label={label}>
  <ul bind:this={bar}>
    {#each tabs as { id, name, icon } (id)}
      <li>
        <a href={`#${id}`} aria-current={id === part.now ? 'true' : undefined}>{#if icon}<Icon name={icon} size={18} />{/if}{name}</a>
      </li>
    {/each}
  </ul>
</nav>
