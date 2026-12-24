'use client';

import { useId, useState, type FormEvent } from 'react';
import { toast } from 'sonner';
import { FieldProblem, problemProps } from '@/components/shared/FieldProblem';
import { Ask, DialogShell } from '@/components/ui/Modal';
import { useAdminAction, useAdminNames } from '@/hooks/useAdmin';
import { ApiError } from '@/lib/api';
import { errorText } from '@/lib/errorText';
import type { NamedFields, NamedItem, NamedList } from '@/lib/services/admin';
import { List, type Column } from './List';
import { Head } from './parts';
import { offWhile } from '@/lib/offWhile';

interface NamesProps {
  title: string;
  text?: string;
  list: NamedList;
  /** The part of the query key that names this list. */
  id: string;
  /** One and many: ['faculty', 'faculties']. */
  name: [string, string];
  search: string;
  /** The column between the name and the buttons. */
  about: Pick<Column<NamedItem>, 'title' | 'width' | 'cell'>;
  /** The words of the window that adds one. */
  add: { text: string; example: string };
  /** What still uses an item: "Communities still use it." */
  inUse: string;
  /** Report types have a second field, with the words that students read. */
  textLabel?: string;
  maxLength?: number;
  label?: (item: NamedItem) => string;
  isFixed?: (item: NamedItem) => boolean;
}

type Open = { kind: 'edit'; item?: NamedItem } | { kind: 'delete' | 'used'; item: NamedItem };

/** Roles, faculties, categories and report types: a short list to add to, rename and delete in. */
export function Names(props: NamesProps) {
  const { title, text, list, id, name, search, about, inUse, isFixed, label = (item) => item.name } = props;
  const [one] = name;
  const [open, setOpen] = useState<Open>();
  const close = () => setOpen(undefined);
  const remove = useAdminAction((item: NamedItem, token) => list.remove(item.id, token), { quiet: true });
  const edit = props.textLabel ? 'Edit' : 'Rename';

  const onDelete = (item: NamedItem) =>
    remove.mutate(item, {
      onSuccess: () => {
        close();
        toast(`${label(item)} deleted`);
      },
      onError: (error) => {
        if (error instanceof ApiError && error.message === 'still in use') setOpen({ kind: 'used', item });
      },
    });

  return (
    <>
      <Head title={title} text={text}>
        <button type="button" className="button is-solid" onClick={() => setOpen({ kind: 'edit' })}>
          Add {one}
        </button>
      </Head>
      <List
        list={useAdminNames(id, list.get, (item) => `${label(item)} ${item.text ?? ''}`)}
        name={name}
        search={search}
        rowKey={(item) => item.id}
        empty={`Add the first ${one}.`}
        columns={[
          { title: title.replace(/ies$/, 'y').replace(/s$/, ''), width: 72 - about.width, cell: (item) => <b>{label(item)}</b> },
          { ...about, wide: true },
          {
            title: 'Actions',
            width: 28,
            cell: (item) =>
              isFixed?.(item) ? (
                <small>Cannot be changed</small>
              ) : (
                <div className="adm-actions">
                  <button type="button" className="button is-small" onClick={() => setOpen({ kind: 'edit', item })}>
                    {edit}
                    <span className="sr-only"> {label(item)}</span>
                  </button>
                  <button
                    type="button"
                    className="button is-small"
                    onClick={() => {
                      remove.reset();
                      setOpen({ kind: item.count ? 'used' : 'delete', item });
                    }}
                  >
                    Delete<span className="sr-only"> {label(item)}</span>
                  </button>
                </div>
              ),
          },
        ]}
      />
      {open?.kind === 'edit' && <EditWindow {...props} item={open.item} onClose={close} />}
      {open?.kind === 'used' && (
        <Ask
          title={`${label(open.item)} is in use`}
          text={`${inUse} ${edit} it instead.`}
          ok={edit}
          onOk={() => setOpen({ kind: 'edit', item: open.item })}
          onClose={close}
        />
      )}
      {open?.kind === 'delete' && (
        <Ask
          title={`Delete ${label(open.item)}?`}
          text="This cannot be undone."
          ok={`Delete ${one}`}
          danger
          busy={remove.isPending}
          error={remove.isError ? errorText(remove.error, `Couldn't delete it. Try again.`) : undefined}
          onOk={() => onDelete(open.item)}
          onClose={close}
        />
      )}
    </>
  );
}

function EditWindow({ list, item, name: [one], add, textLabel, maxLength = 100, onClose }: NamesProps & { item?: NamedItem; onClose: () => void }) {
  const id = useId();
  const [fields, setFields] = useState<NamedFields>({ name: item?.name ?? '', text: item?.text ?? '' });
  const save = useAdminAction((next: NamedFields, token) => list.save(item?.id, next, token), { quiet: true });
  const problem = save.isError ? errorText(save.error, "Couldn't save. Try again.") : undefined;
  const next = { name: fields.name.trim(), text: fields.text.trim() };
  const isSame = next.name === item?.name && next.text === (item?.text ?? '');

  const change = (part: Partial<NamedFields>) => {
    setFields({ ...fields, ...part });
    if (save.isError) save.reset();
  };
  const submit = (e: FormEvent) => {
    e.preventDefault();
    save.mutate(next, {
      onSuccess: () => {
        onClose();
        toast(item ? 'Saved' : `${next.name} added`);
      },
    });
  };

  return (
    <DialogShell labelledBy={id} width={420} onClose={onClose}>
      <form className="ask" onSubmit={submit}>
        <h2 id={id}>{item ? `${textLabel ? 'Edit' : 'Rename'} ${item.name}` : `Add ${one}`}</h2>
        {!item && <p>{add.text}</p>}
        <label className="field">
          Name
          <input
            data-autofocus
            value={fields.name}
            maxLength={maxLength}
            autoComplete="off"
            placeholder={`For example, ${add.example}`}
            onChange={(e) => change({ name: e.target.value })}
            {...problemProps(`${id}-problem`, problem)}
          />
          <FieldProblem id={`${id}-problem`} text={problem} />
        </label>
        {textLabel && (
          <label className="field">
            {textLabel}
            <input value={fields.text} maxLength={120} autoComplete="off" onChange={(e) => change({ text: e.target.value })} />
          </label>
        )}
        <div className="ask-buttons">
          <button type="button" className="button" onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className="button is-solid" {...offWhile(save.isPending || !next.name || (!!textLabel && !next.text) || isSame)}>
            {item ? 'Save' : `Add ${one}`}
          </button>
        </div>
      </form>
    </DialogShell>
  );
}
