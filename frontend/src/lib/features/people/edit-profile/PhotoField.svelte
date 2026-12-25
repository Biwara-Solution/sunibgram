<script lang="ts">
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import type { PickedPhoto } from './photoField.ts';

  interface PhotoFieldProps {
    username: string;
    url?: string | null;
    onPick: (photo: PickedPhoto) => void;
    onRemove: () => void;
  }
  /** The profile photo: choose one, cut it to a square, or take it away. */
  let { username, url, onPick, onRemove }: PhotoFieldProps = $props();
  let file = $state<HTMLInputElement>();
  let crop = $state<{ src: string; name: string }>();
  $effect(() => {
    if (crop) {
      const { src } = crop;
      return () => URL.revokeObjectURL(src);
    }
  });
</script>

<div class="edit-photo">
  <Avatar {username} avatarUrl={url} size={64} />
  <button type="button" class="button is-small" onclick={() => file?.click()}>
    {url ? 'Change photo' : 'Add a photo'}
  </button>
  {#if url}
    <button type="button" class="button is-small is-plain" onclick={onRemove}>Remove</button>
  {/if}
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
    {#await import('#lib/ui/photo/ImageCropModal.svelte') then { default: ImageCropModal }}
      <ImageCropModal
        imageSrc={crop.src}
        filename={crop.name}
        aspect={1}
        onComplete={(cropped, preview) => {
          onPick({ file: cropped, url: preview });
          crop = undefined;
        }}
        onClose={() => (crop = undefined)}
      />
    {/await}
  {/if}
</div>
