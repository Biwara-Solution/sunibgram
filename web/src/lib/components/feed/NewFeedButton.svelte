<script lang="ts">
  import Icon from '#lib/components/ui/Icon.svelte';

  let open = $state(false);
</script>

<button type="button" class="icon-button" aria-label="Make a feed" onclick={() => (open = true)}>
  <Icon name="Plus" size={19} />
</button>
{#if open}
  {#await import('./FeedForm.svelte') then { default: FeedForm }}
    <FeedForm onClose={() => (open = false)} />
  {/await}
{/if}
