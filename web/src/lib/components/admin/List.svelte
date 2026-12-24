<script lang="ts" generics="T">
  import { onDestroy, untrack } from 'svelte';
  import Empty from '#lib/components/ui/Empty.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Menu from '#lib/components/ui/Menu.svelte';
  import MenuItem from '#lib/components/ui/MenuItem.svelte';
  import type { AdminList } from '#lib/hooks/useAdmin.svelte.ts';
  import Failed from './Failed.svelte';
  import type { Column } from './list.ts';

  interface ListProps<T> {
    list: AdminList<T>;
    /** One and many: ['report', 'reports']. */
    name: [string, string];
    search: string;
    filter?: { label: string; options: Record<string, string> };
    columns: Column<T>[];
    rowKey: (row: T) => string | number;
    /** Under "No reports", when nothing was searched. */
    empty: string;
  }
  /** Search, filter, table and pages in one frame. Every list of the admin is this one. */
  let { list, name, search, filter, columns, rowKey, empty }: ListProps<T> = $props();
  const [one, many] = $derived(name);
  const { view, show, query } = $derived(list);
  const q = $derived(view.q);
  const page = $derived(view.page);
  let field = $state<HTMLInputElement>();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let text = $state(untrack(() => list.view.q));
  let sent = untrack(() => list.view.q);
  // The address changed without the field, for example with Back. What is being typed stays.
  $effect.pre(() => {
    const next = q;
    if (next !== sent) text = next;
  });
  onDestroy(() => clearTimeout(timer));
  const type = (value: string) => {
    text = value;
    clearTimeout(timer);
    timer = setTimeout(() => {
      sent = value.trim();
      show({ q: value.trim() });
    }, 250);
  };
  const clear = () => {
    clearTimeout(timer);
    text = '';
    sent = '';
    show({ q: '', filter: '' });
    field?.focus();
  };
  const chosen = $derived(filter?.options[view.filter]);
  const rows = $derived(query.data?.data ?? []);
  const total = $derived(query.data?.meta.total ?? 0);
  const pages = $derived(Math.max(1, Math.ceil(total / (query.data?.meta.limit || 1))));
  const openPages = $derived(
    Array.from({ length: pages }, (_, i) => i + 1).filter((n) => n === 1 || n === pages || Math.abs(n - page) <= 1),
  );
  const isSearch = $derived(!!(q || view.filter || page > 1));
</script>

{#snippet table()}
  <table class="adm-table">
    <caption class="sr-only">{many}</caption>
    <thead>
      <tr>
        {#each columns as c (c.title)}
          <th scope="col" class={c.wide ? 'is-wide' : undefined} style:width={`${c.width}%`}>{c.title}</th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#if query.data}
        {#each rows as row (rowKey(row))}
          <tr>
            {#each columns as c (c.title)}
              <td class={c.wide ? 'is-wide' : undefined}>
                {#if c.text}{c.text(row)}{:else}{@render c.cell?.(row)}{/if}
              </td>
            {/each}
          </tr>
        {/each}
      {:else}
        {#each [0, 1, 2, 3, 4] as i (i)}
          <tr aria-hidden="true">
            {#each columns as c (c.title)}
              <td class={c.wide ? 'is-wide' : undefined}>
                <span class="bone"></span>
              </td>
            {/each}
          </tr>
        {/each}
      {/if}
    </tbody>
  </table>
{/snippet}

<div class="adm-frame" aria-busy={query.isPlaceholderData || undefined}>
  <div class="adm-tools">
    <label class="search-field">
      <Icon name="Search" size={16} />
      <input
        bind:this={field}
        value={text}
        type="text"
        inputmode="search"
        enterkeyhint="search"
        autocomplete="off"
        autocapitalize="none"
        maxlength={100}
        aria-label={search}
        placeholder={search}
        oninput={(e) => type(e.currentTarget.value)}
      />
    </label>
    {#if filter && !chosen}
      <Menu label={`Filter by ${filter.label.toLowerCase()}`} align="start" width={200}>
        {#snippet trigger(props)}
          <button {...props} class="button is-small"> <Icon name="Plus" size={16} />Add filter</button>
        {/snippet}
        <p class="menu-note">{filter.label}</p>
        {#each Object.entries(filter.options) as [value, label] (value)}
          <MenuItem onSelect={() => show({ filter: value })}>
            {label}
          </MenuItem>
        {/each}
      </Menu>
    {/if}
    {#if filter && chosen}
      <span class="adm-chip">
        {filter.label}: {chosen}
        <button
          type="button"
          aria-label="Remove this filter"
          onclick={() => {
            show({ filter: '' });
            field?.focus();
          }}
        >
          <Icon name="X" size={14} />
        </button>
      </span>
    {/if}
  </div>
  {#if query.isError && !query.data}
    <Failed title={`Couldn't load ${many}`} error={query.error} retry={() => void query.refetch()} />
  {:else if query.data && rows.length === 0}
    <Empty title={isSearch ? `No ${many} match` : `No ${many}`} text={isSearch ? 'Remove a filter to see more.' : empty}>
      {#if isSearch}
        <button type="button" class="button" onclick={clear}>Clear filters</button>
      {/if}
    </Empty>
  {:else}
    {@render table()}
  {/if}
  <div class="adm-list-foot" hidden={query.isError && !query.data}>
    <span role="status">
      {query.data
        ? `${total.toLocaleString('en')} ${total === 1 ? one : many}`
        : query.isError
          ? ''
          : `Loading ${many}`}
    </span>
    {#if pages > 1}
      <nav aria-label="Pages">
        <button
          type="button"
          aria-label="Previous page"
          disabled={page === 1}
          onclick={() => show({ page: String(page - 1) })}
        >
          <Icon name="ArrowLeft" size={16} />
        </button>
        {#each openPages as n, i (n)}
          <span>
            {#if n - (openPages[i - 1] ?? 0) > 1}
              <span aria-hidden="true">...</span>
            {/if}
            <button
              type="button"
              aria-label={`Page ${n}`}
              aria-current={n === page ? 'page' : undefined}
              onclick={() => show({ page: String(n) })}
            >
              {n}
            </button>
          </span>
        {/each}
        <button
          type="button"
          aria-label="Next page"
          disabled={page >= pages}
          onclick={() => show({ page: String(page + 1) })}
        >
          <Icon name="ArrowRight" size={16} />
        </button>
      </nav>
    {/if}
  </div>
</div>
