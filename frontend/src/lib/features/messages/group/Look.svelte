<script lang="ts">
  import { untrack } from 'svelte';
  import ImageCropModal from '#lib/ui/photo/ImageCropModal.svelte';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useUpdateGroupRoom } from './useChangeGroup.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import type { GroupSettingsProps } from './groupSettings.ts';
  import { GROUP_NAME_MAX } from '#lib/features/messages/open-chat/newMessage.ts';

  let { room, onClose }: GroupSettingsProps = $props();
  let file: HTMLInputElement;
  let name = $state(untrack(() => room.name ?? ''));
  let photo = $state<{ file: File; url: string }>();
  let crop = $state<{ src: string; name: string }>();
  const update = useUpdateGroupRoom(() => room.room_id);
  const clean = $derived(name.trim());
  $effect(() => {
    const url = photo?.url;
    if (url) return () => URL.revokeObjectURL(url);
  });
  $effect(() => {
    const src = crop?.src;
    if (src) return () => URL.revokeObjectURL(src);
  });
</script>

<Modal title="Name and picture" closeLabel="Back" width={460} {onClose}>
  {#snippet action()}
    <button
      type="submit"
      form="group-look"
      class="button is-solid is-small"
      {...offWhile(!clean || (clean === room.name && !photo) || update.isPending)}
    >
      Save
    </button>
  {/snippet}
  <form
    id="group-look"
    class="group-look"
    onsubmit={(e) => {
      e.preventDefault();
      update.mutate(
        { name: clean, description: room.description ?? undefined, avatar: photo?.file },
        { onSuccess: onClose },
      );
    }}
  >
    <div>
      <Avatar username={clean || 'Group'} avatarUrl={photo?.url ?? room.avatar_url} size={72} class="is-square" />
      <button type="button" class="button is-small" onclick={() => file.click()}> Choose a picture</button>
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
    </div>
    <label class="field">
      Group name<input
        data-autofocus
        value={name}
        maxlength={GROUP_NAME_MAX}
        oninput={(e) => (name = e.currentTarget.value)}
      />
    </label>
    {#if update.isError}
      <Problem>
        {errorText(update.error, "Couldn't save the group. Try again.")}
      </Problem>
    {/if}
  </form>
  {#if crop}
    <ImageCropModal
      imageSrc={crop.src}
      filename={crop.name}
      aspect={1}
      onComplete={(cropped, preview) => {
        photo = { file: cropped, url: preview };
        crop = undefined;
      }}
      onClose={() => (crop = undefined)}
    />
  {/if}
</Modal>
