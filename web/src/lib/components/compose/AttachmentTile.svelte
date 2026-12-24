<script lang="ts">
  import Icon from '#lib/components/ui/Icon.svelte';

  interface AttachmentTileProps {
    url: string;
    isVideo: boolean;
    name: string;
    onRemove: () => void;
  }
  let { url, isVideo, name, onRemove }: AttachmentTileProps = $props();
</script>

<div class="attachment">
  {#if isVideo}
    <video src={url} muted playsinline preload="metadata" aria-label={name}></video>
  {:else}
    <img src={url} alt={name} width={210} height={210} />
  {/if}
  <button type="button" class="attachment-remove" aria-label={`Remove ${name}`} onclick={onRemove}>
    <Icon name="X" size={18} />
  </button>
</div>
