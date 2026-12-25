<script lang="ts">
  import Cropper, { type CropArea } from 'svelte-easy-crop';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { compressImage, IMAGE_MAX_BYTES } from '#lib/platform/photos/compressImage.ts';
  import { getCroppedFile } from '#lib/platform/photos/cropImage.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';

  interface ImageCropModalProps {
    imageSrc: string;
    filename: string;
    aspect: number;
    maxSizeBytes?: number;
    onComplete: (file: File, preview: string) => void;
    onClose: () => void;
  }
  let {
    imageSrc,
    filename,
    aspect,
    maxSizeBytes = IMAGE_MAX_BYTES.avatar,
    onComplete,
    onClose,
  }: ImageCropModalProps = $props();
  let crop = $state({ x: 0, y: 0 });
  let zoom = $state(1);
  let area = $state<CropArea>();
  let busy = $state(false);
  let problem = $state('');
  // The cropper does not say when a picture does not load.
  $effect(() => {
    const probe = new Image();
    probe.onerror = () => (problem = "Couldn't open this photo. Choose another one.");
    probe.src = imageSrc;
    return () => (probe.onerror = null);
  });
  const use = async () => {
    if (!area) return;
    busy = true;
    try {
      const file = await compressImage(await getCroppedFile(imageSrc, area, filename), {
        maxDimension: 1200,
        maxSizeBytes,
      });
      if (file.size > maxSizeBytes) problem = 'This photo is too big. Choose another one.';
      else onComplete(file, URL.createObjectURL(file));
    } catch {
      problem = "Couldn't open this photo. Choose another one.";
    } finally {
      busy = false;
    }
  };
</script>

<Modal title="Crop photo" closeLabel="Cancel" width={480} {onClose}>
  {#snippet footer()}
    <button
      type="button"
      class="button is-solid"
      style:width="100%"
      {...offWhile(!area || busy)}
      onclick={() => void use()}
    >
      Use photo
    </button>
  {/snippet}
  <div class="crop-area">
    <Cropper
      image={imageSrc}
      bind:crop
      bind:zoom
      {aspect}
      cropShape={aspect === 1 ? 'round' : 'rect'}
      showGrid={false}
      oncropcomplete={({ pixels }) => (area = pixels)}
    />
  </div>
  <label class="crop-zoom">
    Zoom
    <input
      type="range"
      min={1}
      max={3}
      step={0.01}
      value={zoom}
      oninput={(e) => (zoom = Number(e.currentTarget.value))}
    />
  </label>
  {#if problem}
    <Problem style="margin: 0 20px 16px">
      {problem}
    </Problem>
  {/if}
</Modal>
