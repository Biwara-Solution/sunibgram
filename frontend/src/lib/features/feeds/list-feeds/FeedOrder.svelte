<script lang="ts">
  import { flushSync, untrack } from 'svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useFeedLinks, useSaveFeedOrder } from './useFeedLinks.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';

  /** Buttons as well as dragging, so it works with a keyboard and on a phone. */
  let { onClose }: { onClose: () => void } = $props();
  const links = useFeedLinks();
  let feeds = $state.raw(untrack(() => links.current));
  let dragged = $state<string>();
  let said = $state('');
  const save = useSaveFeedOrder();
  const move = (key: string, to: number) => {
    const feed = feeds.find((f) => f.key === key);
    if (!feed || to < 0 || to >= feeds.length) return;
    const rest = feeds.filter((f) => f !== feed);
    feeds = [...rest.slice(0, to), feed, ...rest.slice(to)];
    said = `${feed.label}, ${to + 1} of ${feeds.length}`;
  };
  const press = (key: string, to: number, button: HTMLButtonElement) => {
    flushSync(() => move(key, to));
    // A row that moves in the page loses the focus.
    button.focus();
  };
</script>

<Modal title="Order of your feeds" closeLabel="Cancel" width={460} {onClose}>
  {#snippet action()}
    <button
      type="button"
      class="button is-solid is-small"
      {...offWhile(save.isPending)}
      onclick={() =>
        save.mutate(
          feeds.map((f) => f.key),
          { onSuccess: onClose },
        )}
    >
      Save
    </button>
  {/snippet}
  {#if save.isError}
    <Problem style="margin: 12px 20px">
      {errorText(save.error, "Couldn't save the order. Try again.")}
    </Problem>
  {/if}
  <ol class="feed-order">
    {#each feeds as feed, i (feed.key)}
      <li
        draggable="true"
        data-dragged={dragged === feed.key || undefined}
        ondragstart={(e) => {
          if (!e.dataTransfer) return;
          e.dataTransfer.effectAllowed = 'move';
          e.dataTransfer.setData('text/plain', feed.label);
          dragged = feed.key;
        }}
        ondragover={(e) => {
          if (!dragged) return;
          e.preventDefault();
          if (dragged !== feed.key) move(dragged, i);
        }}
        ondrop={(e) => e.preventDefault()}
        ondragend={() => (dragged = undefined)}
      >
        <span class="truncate">{feed.label}</span>
        <!-- At the end of the list a button keeps the focus, so it is not disabled for the browser. -->
        <button
          type="button"
          class="icon-button"
          aria-label={`Move ${feed.label} up`}
          aria-disabled={i === 0}
          onclick={(e) => press(feed.key, i - 1, e.currentTarget)}
        >
          <Icon name="ChevronDown" size={20} style="rotate: 180deg" />
        </button>
        <button
          type="button"
          class="icon-button"
          aria-label={`Move ${feed.label} down`}
          aria-disabled={i === feeds.length - 1}
          onclick={(e) => press(feed.key, i + 1, e.currentTarget)}
        >
          <Icon name="ChevronDown" size={20} />
        </button>
      </li>
    {/each}
  </ol>
  <p role="status" class="sr-only">
    {said}
  </p>
</Modal>
