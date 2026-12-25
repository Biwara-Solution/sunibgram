<script lang="ts">
  import Icon from '#lib/ui/icon/Icon.svelte';
  import SectionTabs from './SectionTabs.svelte';
  import { partOnScreen } from './partOnScreen.svelte.ts';

  interface ContentsProps {
    label: string;
    /** In the order of the page. A group can have a name, such as a month. */
    groups: { name?: string; items: { id: string; name: string; before?: string }[] }[];
  }
  /** The parts of a page beside its text. The one on the screen is marked. */
  let { label, groups }: ContentsProps = $props();
  const items = $derived(groups.flatMap((group) => group.items));
  const part = partOnScreen(() => items.map((item) => item.id));
  let jump = $state<HTMLDetailsElement>();
</script>

<!-- On a phone there is no room beside the text. Short names are a row to swipe, long ones a list that opens. -->
{#if groups.length > 1}
  <SectionTabs {label} tabs={items} />
{:else}
  <details bind:this={jump} class="about-jump">
    <summary>
      <span>{label}: <b>{items.find((item) => item.id === part.now)?.name}</b></span>
      <Icon name="ChevronDown" size={20} />
    </summary>
    <ul>
      {#each items as { id, name } (id)}
        <li>
          <a href={`#${id}`} aria-current={id === part.now ? 'true' : undefined} onclick={() => jump?.removeAttribute('open')}>
            {name}
          </a>
        </li>
      {/each}
    </ul>
  </details>
{/if}
<nav class="about-contents" aria-label={label}>
  <h2>{label}</h2>
  {#each groups as { name, items } (name)}
    {#if name}<h3>{name}</h3>{/if}
    <ul>
      {#each items as { id, name, before } (id)}
        <li>
          <a href={`#${id}`} aria-current={id === part.now ? 'true' : undefined}>
            {#if before}<span>{before}</span>{/if}{name}
          </a>
        </li>
      {/each}
    </ul>
  {/each}
</nav>
