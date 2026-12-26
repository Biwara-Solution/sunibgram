<script lang="ts">
  import { untrack } from 'svelte';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import { useMentionSearch } from './useMentionSearch.svelte.ts';
  import type { MentionUser } from './api.ts';
  import { mentionOptionId } from './mentionAutocomplete.ts';

  const MIRROR_COPIED_PROPS = [
    'box-sizing',
    'width',
    'height',
    'overflow-x',
    'overflow-y',
    'border-top-width',
    'border-right-width',
    'border-bottom-width',
    'border-left-width',
    'border-style',
    'padding-top',
    'padding-right',
    'padding-bottom',
    'padding-left',
    'font-style',
    'font-variant',
    'font-weight',
    'font-stretch',
    'font-size',
    'font-size-adjust',
    'line-height',
    'font-family',
    'text-align',
    'text-transform',
    'text-indent',
    'text-decoration',
    'letter-spacing',
    'word-spacing',
    'tab-size',
    'white-space',
    'word-break',
    'overflow-wrap',
  ] as const;

  function getCaretCoordinates(
    el: HTMLTextAreaElement,
    position: number,
  ): { top: number; left: number; height: number } {
    const doc = el.ownerDocument;
    const div = doc.createElement('div');
    const style = div.style;
    const computed = window.getComputedStyle(el);

    style.position = 'absolute';
    style.visibility = 'hidden';
    style.top = '0';
    style.left = '0';
    style.whiteSpace = 'pre-wrap';
    style.wordWrap = 'break-word';

    for (const prop of MIRROR_COPIED_PROPS) {
      style.setProperty(prop, computed.getPropertyValue(prop));
    }

    div.textContent = el.value.substring(0, position);
    const span = doc.createElement('span');
    span.textContent = el.value.substring(position) || '.';
    div.appendChild(span);
    doc.body.appendChild(div);

    const top = span.offsetTop;
    const left = span.offsetLeft;
    const height = parseInt(computed.lineHeight, 10) || parseInt(computed.fontSize, 10) * 1.2;

    doc.body.removeChild(div);
    return { top, left, height };
  }

  interface MentionAutocompleteProps {
    id?: string;
    query: string;
    /** The text field. */
    anchor: HTMLTextAreaElement | undefined;
    mentionStart: number;
    caretIndex: number;
    activeIndex: number;
    onActiveIndexChange: (i: number) => void;
    onSelect: (user: MentionUser) => void;
    onClose: () => void;
    onResults?: (results: MentionUser[]) => void;
  }
  let {
    id = 'mentions',
    query,
    anchor,
    mentionStart,
    caretIndex,
    activeIndex,
    onActiveIndexChange,
    onSelect,
    onClose,
    onResults,
  }: MentionAutocompleteProps = $props();
  const mentionSearchResult = useMentionSearch(
    () => query,
    () => true,
  );
  const { data, isPending, isError, refetch } = $derived(mentionSearchResult);
  // Without a word nothing is asked, and it would wait for good.
  const searching = $derived(isPending && !!query.trim());
  const results = $derived(data ?? []);
  let popoverRef: HTMLDivElement;
  $effect(() => {
    const found = data ?? [];
    untrack(() => onResults?.(found));
  });
  const count = $derived(results.length);
  $effect(() => {
    // These change the size of the list, so it is placed again.
    void [count, searching, isError];
    const box = popoverRef;
    const anchorEl = anchor;
    if (!anchorEl) return;
    // A popover, so a window or a scroll area around the text cannot cut it off.
    if (!box.matches(':popover-open')) box.showPopover();
    const place = () => {
      const field = anchorEl.getBoundingClientRect();
      const start = getCaretCoordinates(anchorEl, mentionStart);
      const caret = getCaretCoordinates(anchorEl, caretIndex);
      const line = field.top + caret.top - anchorEl.scrollTop;
      const below = line + caret.height + 6;
      const fits = below + box.offsetHeight + 8 <= window.innerHeight;
      box.style.top = `${fits ? below : Math.max(8, line - box.offsetHeight - 6)}px`;
      box.style.left = `${Math.max(8, Math.min(field.left + start.left, window.innerWidth - box.offsetWidth - 8))}px`;
    };
    place();
    window.addEventListener('scroll', place, true);
    window.addEventListener('resize', place);
    return () => {
      window.removeEventListener('scroll', place, true);
      window.removeEventListener('resize', place);
    };
  });
  $effect(() => {
    const onDown = (e: MouseEvent) => {
      const t = e.target as Node;
      if (popoverRef.contains(t)) return;
      if (anchor?.contains(t)) return;
      onClose();
    };
    document.addEventListener('mousedown', onDown);
    return () => document.removeEventListener('mousedown', onDown);
  });
</script>

<div bind:this={popoverRef} {id} popover="manual" role="listbox" aria-label="People" class="menu mention-list">
  {#if searching}
    <p role="status">Searching</p>
  {/if}
  {#if isError && !data}
    <p role="alert">
      Couldn't load people.
      <!-- The cursor stays in the text. -->
      <button type="button" class="link" onmousedown={(e) => e.preventDefault()} onclick={() => void refetch()}>
        Try again
      </button>
    </p>
  {:else if !searching && count === 0}
    <p>No one found</p>
  {/if}
  {#each results as user, i (user.user_id)}
    <!-- The keys stay in the text field, which points at the marked option. -->
    <!-- svelte-ignore a11y_interactive_supports_focus -->
    <div
      id={mentionOptionId(id, i)}
      role="option"
      aria-selected={i === activeIndex}
      class="mention-option"
      onpointerenter={() => onActiveIndexChange(i)}
      // Before the text field loses the cursor.
      onmousedown={(e) => {
        e.preventDefault();
        onSelect(user);
      }}
    >
      <Avatar username={user.username} avatarUrl={user.user_profile || null} size={32} />
      <span class="truncate">
        <b>{user.username}</b>
        {user.name}
      </span>
    </div>
  {/each}
</div>
