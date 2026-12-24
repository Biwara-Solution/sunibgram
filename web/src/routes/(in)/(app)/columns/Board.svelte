<script lang="ts">
  import { flushSync } from 'svelte';
  import AddColumn from '#lib/components/columns/AddColumn.svelte';
  import ColumnView from '#lib/components/columns/ColumnView.svelte';
  import { pageOf } from '#lib/components/columns/columnView.ts';
  import { columnKey, columns as store, type Column } from '#lib/stores/columns.svelte.ts';

  let board = $state<HTMLDivElement>();
  let said = $state('');
  const columns = $derived(store.all);
  const change = (to: (all: Column[]) => Column[]) => store.change(to);
  const move = (from: number, to: number) => {
    const button = document.activeElement as HTMLElement | null;
    const places = [...board!.querySelectorAll('.board-scroll')].map((list) => [list, list.scrollTop] as const);
    const title = pageOf(columns[from])[0];
    flushSync(() => {
      change((all) => all.with(from, all[to]).with(to, all[from]));
      said = `${title}, ${to + 1} of ${columns.length}`;
    });
    // A column that moves in the page loses its place and the focus.
    places.forEach(([list, top]) => (list.scrollTop = top));
    button?.focus();
  };
  const add = (column: Column) => {
    const key = columnKey(column);
    const has = columns.findIndex((other) => columnKey(other) === key);
    if (has < 0) flushSync(() => change((all) => [...all, column]));
    const added = board?.children[has < 0 ? columns.length : has];
    added?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    added?.querySelector('a')?.focus({ preventScroll: true });
  };
  const remove = (key: string) => {
    flushSync(() => change((all) => all.filter((column) => columnKey(column) !== key)));
    board?.querySelector<HTMLElement>('.board-add button')?.focus();
  };
</script>

<div bind:this={board} class="board">
  {#each columns as column, i (columnKey(column))}
    <ColumnView
      {column}
      isFirst={i === 0}
      isLast={i === columns.length - 1}
      onMove={(step) => move(i, i + step)}
      onLive={() => change((all) => all.with(i, { ...column, live: !column.live }))}
      onRemove={() => remove(columnKey(column))}
    />
  {/each}
  <AddColumn {columns} onAdd={add} />
  <p role="status" class="sr-only">{said}</p>
</div>
