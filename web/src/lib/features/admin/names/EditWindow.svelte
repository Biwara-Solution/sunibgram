<script lang="ts">
  import { untrack } from 'svelte';
  import { toast } from 'svelte-sonner';
  import FieldProblem from '#lib/ui/form/FieldProblem.svelte';
  import { problemProps } from '#lib/ui/form/fieldProblem.ts';
  import DialogShell from '#lib/ui/dialog/DialogShell.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useAdminAction } from '#lib/features/admin/useAdmin.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import type { NamedFields, NamedItem } from './api.ts';
  import type { NamesProps } from './names.ts';

  let {
    list,
    item,
    name: names,
    add,
    textLabel,
    maxLength = 100,
    onClose,
  }: NamesProps & { item?: NamedItem; onClose: () => void } = $props();
  const id = $props.id();
  const one = $derived(names[0]);
  let fields = $state<NamedFields>(untrack(() => ({ name: item?.name ?? '', text: item?.text ?? '' })));
  const save = useAdminAction(
    (next: NamedFields, token) => list.save(item?.id, next, token),
    { quiet: true },
  );
  const problem = $derived(save.isError ? errorText(save.error, "Couldn't save. Try again.") : undefined);
  const next = $derived({ name: fields.name.trim(), text: fields.text.trim() });
  const isSame = $derived(next.name === item?.name && next.text === (item?.text ?? ''));
  const change = (part: Partial<NamedFields>) => {
    fields = { ...fields, ...part };
    if (save.isError) save.reset();
  };
  const submit = (e: Event) => {
    e.preventDefault();
    // Read before the window closes: its props are gone after that.
    const done = item ? 'Saved' : `${next.name} added`;
    save.mutate(next, {
      onSuccess: () => {
        onClose();
        toast(done);
      },
    });
  };
</script>

<DialogShell labelledBy={id} width={420} {onClose}>
  <form class="ask" onsubmit={submit}>
    <h2 {id}>{item ? `${textLabel ? 'Edit' : 'Rename'} ${item.name}` : `Add ${one}`}</h2>
    {#if !item}
      <p>{add.text}</p>
    {/if}
    <label class="field">
      Name<input
        data-autofocus
        value={fields.name}
        maxlength={maxLength}
        autocomplete="off"
        placeholder={`For example, ${add.example}`}
        oninput={(e) => change({ name: e.currentTarget.value })}
        {...problemProps(`${id}-problem`, problem)}
      />
      <FieldProblem id={`${id}-problem`} text={problem} />
    </label>
    {#if textLabel}
      <label class="field">
        {textLabel}
        <input
          value={fields.text}
          maxlength={120}
          autocomplete="off"
          oninput={(e) => change({ text: e.currentTarget.value })}
        />
      </label>
    {/if}
    <div class="ask-buttons">
      <button type="button" class="button" onclick={onClose}>Cancel</button>
      <button
        type="submit"
        class="button is-solid"
        {...offWhile(save.isPending || !next.name || (!!textLabel && !next.text) || isSame)}
      >
        {item ? 'Save' : `Add ${one}`}
      </button>
    </div>
  </form>
</DialogShell>
