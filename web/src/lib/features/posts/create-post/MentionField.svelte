<script lang="ts">
  import { untrack } from 'svelte';
  import MentionAutocomplete from '#lib/features/people/mention/MentionAutocomplete.svelte';
  import { mentionOptionId } from '#lib/features/people/mention/mentionAutocomplete.ts';
  import type { MentionUser } from '#lib/features/people/mention/api.ts';

  /** The `@name` the cursor is in, if there is one. */
  function mentionAt(text: string, caret: number) {
    const found = /(?:^|\s)@([a-zA-Z0-9_.]{0,30})$/.exec(text.slice(0, caret));
    return found ? { query: found[1], start: caret - found[1].length - 1, end: caret } : undefined;
  }

  interface MentionFieldProps {
    value: string;
    onChange: (value: string) => void;
    /** Gets the id of everyone picked from the list. Pass it to encodeMentions before sending. */
    mentions: Map<string, number>;
    label: string;
    placeholder?: string;
    autoFocus?: boolean;
  }
  /** A text field that grows with its text and offers people after an @. */
  let { value, onChange, mentions, label, placeholder, autoFocus }: MentionFieldProps = $props();
  let field = $state<HTMLTextAreaElement>();
  let mention = $state<ReturnType<typeof mentionAt>>();
  let people = $state.raw<MentionUser[]>([]);
  let at = $state(0);
  // Behind the text that is there already. The browser's own autofocus gives up when a menu had the focus.
  let caret = untrack(() => (autoFocus ? value.length : undefined));
  const listId = $props.id();
  const isOpen = $derived(!!mention?.query && people.length > 0);
  $effect(() => {
    void value;
    const el = untrack(() => field);
    if (!el) return;
    el.style.height = 'auto';
    el.style.height = `${el.scrollHeight}px`;
    if (caret === undefined) return;
    el.focus();
    el.setSelectionRange(caret, caret);
    caret = undefined;
  });
  const replace = (start: number, end: number, text: string) => {
    caret = start + text.length;
    onChange(value.slice(0, start) + text + value.slice(end));
  };
  export function insert(text: string) {
    replace(field?.selectionStart ?? value.length, field?.selectionEnd ?? value.length, text);
  }
  export function focus() {
    field?.focus();
  }
  const pick = (person: MentionUser) => {
    if (!mention) return;
    mentions.set(person.username, Number(person.user_id));
    replace(mention.start, mention.end, `@${person.username} `);
    mention = undefined;
  };
  const showPeople = (found: MentionUser[]) => {
    people = found;
    at = 0;
  };
  const onKeyDown = (e: KeyboardEvent) => {
    if (!mention?.query || (!isOpen && e.key !== 'Escape')) return;
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (step) at = (at + step + people.length) % people.length;
    else if (e.key === 'Enter' || e.key === 'Tab') pick(people[at]);
    else if (e.key === 'Escape') mention = undefined;
    else return;
    e.preventDefault();
    e.stopPropagation();
  };
</script>

<textarea
  bind:this={field}
  class="mention-field"
  rows={1}
  {value}
  {placeholder}
  data-autofocus={autoFocus || undefined}
  aria-label={label}
  role="combobox"
  aria-autocomplete="list"
  aria-expanded={isOpen}
  aria-controls={listId}
  aria-activedescendant={isOpen ? mentionOptionId(listId, at) : undefined}
  oninput={(e) => {
    onChange(e.currentTarget.value);
    mention = mentionAt(e.currentTarget.value, e.currentTarget.selectionStart);
  }}
  onkeydown={onKeyDown}></textarea>
{#if mention?.query}
  <MentionAutocomplete
    id={listId}
    query={mention.query}
    anchor={field}
    mentionStart={mention.start}
    caretIndex={mention.end}
    activeIndex={at}
    onActiveIndexChange={(value) => (at = value)}
    onSelect={pick}
    onClose={() => (mention = undefined)}
    onResults={showPeople}
  />
{/if}
