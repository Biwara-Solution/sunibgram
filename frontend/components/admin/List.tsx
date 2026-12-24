'use client';

import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Empty } from '@/components/ui/Empty';
import { ArrowLeft, ArrowRight, Plus, Search, X } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import type { AdminList } from '@/hooks/useAdmin';
import { Failed } from './parts';

export interface Column<T> {
  title: string;
  /** Percent of the table. */
  width: number;
  /** Left out on a phone, where the first column has to tell enough. */
  wide?: boolean;
  cell: (row: T) => ReactNode;
}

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
export function List<T>({ list: { view, show, query }, name: [one, many], search, filter, columns, rowKey, empty }: ListProps<T>) {
  const { q, page } = view;
  const field = useRef<HTMLInputElement>(null);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const [text, setText] = useState(q);
  const [shown, setShown] = useState(q);
  const [sent, setSent] = useState(q);
  // The address changed without the field, for example with Back. What is being typed stays.
  if (shown !== q) {
    setShown(q);
    if (q !== sent) setText(q);
  }
  useEffect(() => () => clearTimeout(timer.current), []);

  const type = (value: string) => {
    setText(value);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => {
      setSent(value.trim());
      show({ q: value.trim() });
    }, 250);
  };
  const clear = () => {
    clearTimeout(timer.current);
    setText('');
    setSent('');
    show({ q: '', filter: '' });
    field.current?.focus();
  };

  const chosen = filter?.options[view.filter];
  const rows = query.data?.data ?? [];
  const total = query.data?.meta.total ?? 0;
  const pages = Math.max(1, Math.ceil(total / (query.data?.meta.limit || 1)));
  const isOpen = (n: number) => n === 1 || n === pages || Math.abs(n - page) <= 1;

  let body: ReactNode;
  if (query.isError && !query.data) {
    body = <Failed title={`Couldn't load ${many}`} error={query.error} retry={() => void query.refetch()} />;
  } else if (query.data && rows.length === 0) {
    const isSearch = !!(q || view.filter || page > 1);
    body = (
      <Empty title={isSearch ? `No ${many} match` : `No ${many}`} text={isSearch ? 'Remove a filter to see more.' : empty}>
        {isSearch && (
          <button type="button" className="button" onClick={clear}>
            Clear filters
          </button>
        )}
      </Empty>
    );
  } else {
    body = (
      <table className="adm-table">
        <caption className="sr-only">{many}</caption>
        <thead>
          <tr>
            {columns.map((c) => (
              <th key={c.title} scope="col" className={c.wide ? 'is-wide' : undefined} style={{ width: `${c.width}%` }}>
                {c.title}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {query.data
            ? rows.map((row) => (
                <tr key={rowKey(row)}>
                  {columns.map((c) => (
                    <td key={c.title} className={c.wide ? 'is-wide' : undefined}>
                      {c.cell(row)}
                    </td>
                  ))}
                </tr>
              ))
            : [0, 1, 2, 3, 4].map((i) => (
                <tr key={i} aria-hidden="true">
                  {columns.map((c) => (
                    <td key={c.title} className={c.wide ? 'is-wide' : undefined}>
                      <span className="bone" />
                    </td>
                  ))}
                </tr>
              ))}
        </tbody>
      </table>
    );
  }

  return (
    <div className="adm-frame" aria-busy={query.isPlaceholderData || undefined}>
      <div className="adm-tools">
        <label className="search-field">
          <Search size={16} />
          <input
            ref={field}
            value={text}
            type="text"
            inputMode="search"
            enterKeyHint="search"
            autoComplete="off"
            autoCapitalize="none"
            maxLength={100}
            aria-label={search}
            placeholder={search}
            onChange={(e) => type(e.target.value)}
          />
        </label>
        {filter && !chosen && (
          <Menu
            label={`Filter by ${filter.label.toLowerCase()}`}
            align="start"
            width={200}
            trigger={(props) => (
              <button {...props} className="button is-small">
                <Plus size={16} />
                Add filter
              </button>
            )}
          >
            <p className="menu-note">{filter.label}</p>
            {Object.entries(filter.options).map(([value, label]) => (
              <MenuItem key={value} onSelect={() => show({ filter: value })}>
                {label}
              </MenuItem>
            ))}
          </Menu>
        )}
        {filter && chosen && (
          <span className="adm-chip">
            {filter.label}: {chosen}
            <button
              type="button"
              aria-label="Remove this filter"
              onClick={() => {
                show({ filter: '' });
                field.current?.focus();
              }}
            >
              <X size={14} />
            </button>
          </span>
        )}
      </div>
      {body}
      <div className="adm-list-foot" hidden={query.isError && !query.data}>
        <span role="status">
          {query.data ? `${total.toLocaleString('en')} ${total === 1 ? one : many}` : query.isError ? '' : `Loading ${many}`}
        </span>
        {pages > 1 && (
          <nav aria-label="Pages">
            <button type="button" aria-label="Previous page" disabled={page === 1} onClick={() => show({ page: String(page - 1) })}>
              <ArrowLeft size={16} />
            </button>
            {Array.from({ length: pages }, (_, i) => i + 1)
              .filter(isOpen)
              .map((n, i, all) => (
                <span key={n}>
                  {n - (all[i - 1] ?? 0) > 1 && <span aria-hidden="true">...</span>}
                  <button
                    type="button"
                    aria-label={`Page ${n}`}
                    aria-current={n === page ? 'page' : undefined}
                    onClick={() => show({ page: String(n) })}
                  >
                    {n}
                  </button>
                </span>
              ))}
            <button type="button" aria-label="Next page" disabled={page >= pages} onClick={() => show({ page: String(page + 1) })}>
              <ArrowRight size={16} />
            </button>
          </nav>
        )}
      </div>
    </div>
  );
}
