<script lang="ts">
  import { untrack } from 'svelte';
  import { toast } from 'svelte-sonner';
  import Ask from '#lib/components/ui/Ask.svelte';
  import Modal from '#lib/components/ui/Modal.svelte';
  import Problem from '#lib/components/ui/Problem.svelte';
  import { useArchiveAfter, useCountOldPosts } from '#lib/hooks/useArchive.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import { ARCHIVE_AFTER } from './archiveOld.ts';

  /** Chooses when old posts go to the archive by themselves. It says first how many leave now. */
  let { now, onClose }: { now: number; onClose: () => void } = $props();
  let days = $state(untrack(() => now));
  let asking = $state(false);
  const old = useCountOldPosts(() => (asking ? days : 0));
  const save = useArchiveAfter();
  const label = $derived(ARCHIVE_AFTER.find((c) => c.days === days)?.label);
  const count = $derived(old.data?.count);
  const submit = () =>
    save.mutate(days, {
      onSuccess: () => {
        onClose();
        toast(days ? `Posts go to your archive after ${label}` : 'Old posts stay');
      },
    });
</script>

{#if asking}
  <Ask
    title={`Archive posts older than ${label}?`}
    text={old.isError
      ? "Couldn't count your posts. You can restore every post."
      : count === undefined
        ? 'Counting your posts.'
        : count === 0
          ? 'None of your posts is that old yet. Later ones leave when they are.'
          : `This hides ${count === 1 ? '1 post' : `${count} posts`} now. You can restore ${count === 1 ? 'it' : 'them'}.`}
    ok={count === 0 ? 'Turn on' : 'Archive them'}
    busy={save.isPending || old.isPending}
    error={save.isError ? "Couldn't save. Try again." : undefined}
    onOk={submit}
    onClose={() => (asking = false)}
  />
{:else}
  <Modal title="Archive old posts" width={420} {onClose}>
    {#snippet footer()}
      <button
        type="button"
        class="button is-solid"
        style:width="100%"
        {...offWhile(days === now || save.isPending)}
        onclick={() => (days ? (asking = true) : submit())}
      >
        Save
      </button>
    {/snippet}
    <div style:padding="16px 20px">
      <fieldset class="choices">
        <legend style:font-weight="600">Archive my posts after</legend>
        {#each ARCHIVE_AFTER as choice (choice.days)}
          <label class="choice">
            <input type="radio" name="after" checked={days === choice.days} onchange={() => (days = choice.days)} />
            {choice.label}
          </label>
        {/each}
      </fieldset>
      <p style:margin-top="6px" style:color="var(--ter)" style:font-size="13.5px">Pinned posts stay.</p>
      {#if save.isError}
        <Problem>Couldn't save. Try again.</Problem>
      {/if}
    </div>
  </Modal>
{/if}
