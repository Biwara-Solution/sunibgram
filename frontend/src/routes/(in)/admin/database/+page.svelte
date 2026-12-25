<script lang="ts" module>
  import Card from '#lib/features/admin/Card.svelte';
  import Head from '#lib/features/admin/Head.svelte';
  import List from '#lib/features/admin/List.svelte';
  import Sheet from '#lib/features/admin/Sheet.svelte';
  import { useAdminNames } from '#lib/features/admin/useAdmin.svelte.ts';
  import { getTables, type SchemaColumn, type SchemaTable } from '#lib/features/admin/database/api.ts';

  function describe(c: SchemaColumn) {
    const parts = [c.type];
    if (c.is_pk) parts.push('key');
    else if (c.is_unique) parts.push('unique');
    if (c.nullable) parts.push('can be empty');
    if (c.fk_table) parts.push(`points to ${c.fk_table}.${c.fk_column}`);
    return parts.join(', ');
  }
</script>

<script lang="ts">
  const list = useAdminNames('tables', getTables, (t) => `${t.name} ${t.about}`);
  let open = $state<SchemaTable>();
</script>

{#snippet tableCell(t: SchemaTable)}
  <button type="button" class="adm-open" onclick={() => (open = t)}>
    <!-- A long name breaks after an underscore. -->
    {#each t.name.split(/(?<=_)/) as part, i (i)}<span>{part}<wbr /></span>{/each}
  </button>
{/snippet}

<Head title="Database" text="A list of tables for developers. Nothing can be changed here." />
<List
  {list}
  name={['table', 'tables']}
  search="Search tables"
  rowKey={(t) => t.name}
  empty="The database has no tables yet."
  columns={[
    {
      title: 'Table',
      width: 36,
      cell: tableCell,
    },
    { title: 'What it holds', width: 46, text: (t) => t.about },
    { title: 'Columns', width: 18, wide: true, text: (t) => t.columns.length },
  ]}
/>
{#if open}
  <Sheet title={open.name} text={open.about} onClose={() => (open = undefined)}>
    <Card title="Columns" facts={open.columns.map((c): [string, string] => [c.name, describe(c)])} />
    {#if open.referenced_by.length > 0}
      <Card
        title="Used by"
        facts={open.referenced_by.map((r): [string, string] => [
          `${r.from_table}.${r.from_column}`,
          `points to ${r.to_column}`,
        ])}
      />
    {/if}
  </Sheet>
{/if}
