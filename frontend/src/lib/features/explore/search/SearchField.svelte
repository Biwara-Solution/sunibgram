<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { addRecentSearch, getRecentSearches, saveRecentSearches } from './searchHistory.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import Hints from './Hints.svelte';

  interface SearchFieldProps {
    /** What the page shows results for now. */
    q: string;
    onSearch: (words: string) => void;
    /** The page under the field. Hints and earlier searches take its place while the reader types. */
    children: Snippet;
  }
  let { q, onSearch, children }: SearchFieldProps = $props();
  let box: HTMLDivElement;
  let input: HTMLInputElement;
  let open = $state(false);
  let recent = $state.raw<string[]>([]);
  // What is typed. A new search of the page replaces it.
  let text = $derived(q);
  const words = $derived(text.trim());
  const show = () => {
    recent = getRecentSearches(auth.user?.id);
    open = true;
  };
  const search = (next: string) => {
    if (next) addRecentSearch(auth.user?.id, next);
    text = next;
    open = false;
    // On a phone this also closes the keyboard, so the results are in view.
    input.blur();
    if (next !== q) onSearch(next);
  };
  const keep = (next: string[]) => {
    saveRecentSearches(auth.user?.id, next);
    recent = next;
    input.focus();
  };
  $effect(() => {
    if (!open) return;
    const close = (e: Event) => {
      if (!box.contains(e.target as Node)) open = false;
    };
    document.addEventListener('pointerdown', close);
    document.addEventListener('focusin', close);
    return () => {
      document.removeEventListener('pointerdown', close);
      document.removeEventListener('focusin', close);
    };
  });
  const panel = $derived(
    open && words && words !== q ? 'hints' : open && !words && recent.length > 0 ? 'recent' : undefined,
  );
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  bind:this={box}
  onkeydown={(e) => {
    if (e.key !== 'Escape' || !panel) return;
    open = false;
    input.focus();
  }}
>
  <form
    role="search"
    class="search-form"
    onsubmit={(e) => {
      e.preventDefault();
      if (words) search(words);
    }}
  >
    <label class="search-field">
      <Icon name="Search" size={20} />
      <input
        bind:this={input}
        value={text}
        type="text"
        inputmode="search"
        enterkeyhint="search"
        aria-label="Search"
        placeholder="Search people, posts and communities"
        autocomplete="off"
        autocapitalize="none"
        maxlength={100}
        onfocus={show}
        onclick={show}
        oninput={(e) => {
          text = e.currentTarget.value;
          show();
        }}
      />
    </label>
    {#if text}
      <button
        type="button"
        class="icon-button"
        aria-label="Clear search"
        onclick={() => {
          text = '';
          if (q) onSearch('');
          input.focus();
        }}
      >
        <Icon name="X" size={18} />
      </button>
    {/if}
  </form>
  {#if panel === 'hints'}
    <Hints {words} onSearch={search} />
  {:else if panel === 'recent'}
    <section aria-label="Recent searches">
      <header class="search-title">
        <h2>Recent</h2>
        <button type="button" class="button is-plain is-small" onclick={() => keep([])}> Clear all</button>
      </header>
      <ul>
        {#each recent as word (word)}
          <li class="recent-row">
            <button type="button" onclick={() => search(word)}>
              <Icon name="Clock" size={18} />
              <span class="truncate">{word}</span>
            </button>
            <button
              type="button"
              class="icon-button"
              aria-label={`Remove ${word}`}
              onclick={() => keep(recent.filter((other) => other !== word))}
            >
              <Icon name="X" size={18} />
            </button>
          </li>
        {/each}
      </ul>
      <p class="list-note">Only you can see these.</p>
    </section>
  {:else}
    {@render children()}
  {/if}
</div>
