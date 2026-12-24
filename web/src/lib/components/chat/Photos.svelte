<script lang="ts">
  import DialogShell from '#lib/components/ui/DialogShell.svelte';
  import PhotoStage from '#lib/components/ui/PhotoStage.svelte';

  let { images, sender }: { images: { url: string; small_url?: string }[]; sender: string } = $props();
  let opened = $state<number>();
  const photos = $derived(
    images.map(({ url, small_url }, i) => ({
      url,
      small: small_url || url,
      alt: `Photo ${i + 1} of ${images.length} from ${sender}`,
    })),
  );
</script>

<div class={`message-photos${images.length > 1 ? ' is-many' : ''}`}>
  {#each photos as { url, small, alt }, i (url)}
    <button type="button" onclick={() => (opened = i)}>
      <img src={small} {alt} width={240} height={160} loading="lazy" />
    </button>
  {/each}
  {#if opened !== undefined}
    <DialogShell label={`Photo from ${sender}`} class="viewer" onClose={() => (opened = undefined)}>
      <PhotoStage {photos} start={opened} onClose={() => (opened = undefined)} />
    </DialogShell>
  {/if}
</div>
