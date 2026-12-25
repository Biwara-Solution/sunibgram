<script lang="ts">
  import { untrack } from 'svelte';
  import { toast } from 'svelte-sonner';
  import { isCode } from '#lib/platform/api/api.ts';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useAdminAction, useAdminNames } from '#lib/features/admin/useAdmin.svelte.ts';
  import type { NamedItem } from './api.ts';
  import EditWindow from './EditWindow.svelte';
  import Head from '#lib/features/admin/Head.svelte';
  import List from '#lib/features/admin/List.svelte';
  import type { NamesProps } from './names.ts';

  type Open = { kind: 'edit'; item?: NamedItem } | { kind: 'delete' | 'used'; item: NamedItem };
  /** Roles, faculties, categories and report types: a short list to add to, rename and delete in. */
  let props: NamesProps = $props();
  const { title, text, list, id, name, search, about, inUse, isFixed, label = (item: NamedItem) => item.name } = $derived(props);
  const [one] = $derived(name);
  // One list per page: the id, the list and the words for its rows never change.
  const rows = untrack(() => useAdminNames(id, list.get, (item) => `${label(item)} ${item.text ?? ''}`));
  let open = $state<Open>();
  const close = () => (open = undefined);
  const remove = useAdminAction(
    (item: NamedItem, token) => list.remove(item.id, token),
    { quiet: true },
  );
  const edit = $derived(props.textLabel ? 'Edit' : 'Rename');
  const onDelete = (item: NamedItem) =>
    remove.mutate(item, {
      onSuccess: () => {
        close();
        toast(`${label(item)} deleted`);
      },
      onError: (error) => {
        if (isCode(error, 'still_in_use')) open = { kind: 'used', item };
      },
    });
</script>

{#snippet nameCell(item: NamedItem)}
  <b>{label(item)}</b>
{/snippet}

{#snippet actionsCell(item: NamedItem)}
  {#if isFixed?.(item)}
    <small>Cannot be changed</small>
  {:else}
    <div class="adm-actions">
      <button type="button" class="button is-small" onclick={() => (open = { kind: 'edit', item })}>
        {edit}<span class="sr-only"> {label(item)}</span>
      </button>
      <button
        type="button"
        class="button is-small"
        onclick={() => {
          remove.reset();
          open = { kind: item.count ? 'used' : 'delete', item };
        }}
      >
        Delete<span class="sr-only"> {label(item)}</span>
      </button>
    </div>
  {/if}
{/snippet}

<Head {title} {text}>
  <button type="button" class="button is-solid" onclick={() => (open = { kind: 'edit' })}>
    Add {one}
  </button>
</Head>
<List
  list={rows}
  {name}
  {search}
  rowKey={(item) => item.id}
  empty={`Add the first ${one}.`}
  columns={[
    { title: title.replace(/ies$/, 'y').replace(/s$/, ''), width: 72 - about.width, cell: nameCell },
    { ...about, wide: true },
    {
      title: 'Actions',
      width: 28,
      cell: actionsCell,
    },
  ]}
/>
{#if open?.kind === 'edit'}
  <EditWindow {...props} item={open.item} onClose={close} />
{/if}
{#if open?.kind === 'used'}
  <Ask
    title={`${label(open.item)} is in use`}
    text={`${inUse} ${edit} it instead.`}
    ok={edit}
    onOk={() => (open = { kind: 'edit', item: open!.item! })}
    onClose={close}
  />
{/if}
{#if open?.kind === 'delete'}
  <Ask
    title={`Delete ${label(open.item)}?`}
    text="This cannot be undone."
    ok={`Delete ${one}`}
    danger
    busy={remove.isPending}
    error={remove.isError ? errorText(remove.error, `Couldn't delete it. Try again.`) : undefined}
    onOk={() => onDelete(open!.item!)}
    onClose={close}
  />
{/if}
