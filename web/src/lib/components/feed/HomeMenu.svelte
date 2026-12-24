<script lang="ts">
  import { goto } from '$app/navigation';
  import { MediaQuery } from 'svelte/reactivity';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Menu from '#lib/components/ui/Menu.svelte';
  import MenuItem from '#lib/components/ui/MenuItem.svelte';

  /** At the right of the title of Home. */
  const hasSpace = new MediaQuery('(min-width: 1100px)');
  let ordering = $state(false);
</script>

<Menu label="Feed options">
  {#snippet trigger(props)}
    <button {...props} class="icon-button" aria-label="Feed options">
      <Icon name="Columns" size={22} />
    </button>
  {/snippet}
  {#if hasSpace.current}
    <MenuItem icon="Columns" onSelect={() => goto('/columns')}>Open columns</MenuItem>
  {/if}
  <MenuItem icon="List" onSelect={() => (ordering = true)}>Order of your feeds</MenuItem>
</Menu>
{#if ordering}
  {#await import('./FeedOrder.svelte') then { default: FeedOrder }}
    <FeedOrder onClose={() => (ordering = false)} />
  {/await}
{/if}
