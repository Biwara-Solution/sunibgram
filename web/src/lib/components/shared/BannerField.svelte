<script lang="ts">
  import ImageCropModal from '#lib/components/profile/ImageCropModal.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import { IMAGE_MAX_BYTES } from '#lib/compressImage.ts';
  import type { NewBanner } from './bannerField.ts';

  interface BannerFieldProps {
    what: 'banner' | 'poster';
    /** The address of the picture that is saved already. */
    saved?: string;
    value: NewBanner;
    onChange: (value: NewBanner) => void;
  }
  /** The wide picture on top of a community or an event: choose, crop, change, remove. */
  let { what, saved, value, onChange }: BannerFieldProps = $props();
  let file = $state<HTMLInputElement>();
  let crop = $state<{ src: string; name: string }>();
  const url = $derived(value === 'removed' ? undefined : (value?.url ?? saved));
  $effect(() => {
    if (!value || value === 'removed') return;
    const { url: old } = value;
    return () => URL.revokeObjectURL(old);
  });
  $effect(() => {
    if (!crop) return;
    const { src } = crop;
    return () => URL.revokeObjectURL(src);
  });
</script>

<div class="banner-field">
  {#if url}
    <img src={url} alt={what === 'banner' ? 'Banner' : 'Poster'} width={440} height={104} />
  {/if}
  <div>
    <button type="button" class={url ? 'button is-small' : 'button is-plain'} onclick={() => file?.click()}>
      <Icon name="ImageIcon" size={20} />
      {url ? `Change ${what}` : `Choose a ${what}`}
    </button>
    {#if url}
      <button type="button" class="button is-small" onclick={() => onChange(saved ? 'removed' : undefined)}>
        Remove
      </button>
    {/if}
  </div>
  <input
    bind:this={file}
    type="file"
    hidden
    accept="image/jpeg,image/png,image/webp"
    onchange={(e) => {
      const picked = e.currentTarget.files?.[0];
      e.currentTarget.value = '';
      if (picked) crop = { src: URL.createObjectURL(picked), name: picked.name };
    }}
  />
  {#if crop}
    <ImageCropModal
      imageSrc={crop.src}
      filename={crop.name}
      aspect={3}
      maxSizeBytes={IMAGE_MAX_BYTES.banner}
      onComplete={(cropped, preview) => {
        onChange({ file: cropped, url: preview });
        crop = undefined;
      }}
      onClose={() => (crop = undefined)}
    />
  {/if}
</div>
