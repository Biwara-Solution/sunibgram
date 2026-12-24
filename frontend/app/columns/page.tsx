'use client';

import Link from 'next/link';
import { useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import { AddColumn } from '@/components/columns/AddColumn';
import { ColumnView, pageOf } from '@/components/columns/ColumnView';
import { Page } from '@/components/layout/Page';
import { Empty } from '@/components/ui/Empty';
import { useMediaQuery } from '@/hooks/useMediaQuery';
import { useAuthStore } from '@/stores/authStore';
import { columnKey, useColumns, type Column } from '@/stores/columnsStore';

export default function ColumnsPage() {
  const isWide = useMediaQuery('(min-width: 1100px)');
  const userId = useAuthStore((s) => s.user?.id);
  const back = (
    <Link href="/" className="button is-small">
      Back to one column
    </Link>
  );
  return (
    <Page title="Columns" back={isWide ? undefined : '/'} extra={isWide && back}>
      {isWide ? (
        userId && <Board userId={userId} />
      ) : (
        <Empty title="Columns need a wider window" text="Your columns come back when the window is wide enough.">
          {back}
        </Empty>
      )}
    </Page>
  );
}

function Board({ userId }: { userId: number }) {
  const board = useRef<HTMLDivElement>(null);
  const [said, setSaid] = useState('');
  const { columns, change } = useColumns(userId);

  const move = (from: number, to: number) => {
    const button = document.activeElement as HTMLElement | null;
    const places = [...board.current!.querySelectorAll('.board-scroll')].map((list) => [list, list.scrollTop] as const);
    flushSync(() => {
      change((all) => all.with(from, all[to]).with(to, all[from]));
      setSaid(`${pageOf(columns[from])[0]}, ${to + 1} of ${columns.length}`);
    });
    // A column that moves in the page loses its place and the focus.
    places.forEach(([list, top]) => (list.scrollTop = top));
    button?.focus();
  };

  const add = (column: Column) => {
    const key = columnKey(column);
    const has = columns.findIndex((other) => columnKey(other) === key);
    if (has < 0) flushSync(() => change((all) => [...all, column]));
    const added = board.current?.children[has < 0 ? columns.length : has];
    added?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    added?.querySelector('a')?.focus({ preventScroll: true });
  };

  const remove = (key: string) => {
    flushSync(() => change((all) => all.filter((column) => columnKey(column) !== key)));
    board.current?.querySelector<HTMLElement>('.board-add button')?.focus();
  };

  return (
    <div ref={board} className="board">
      {columns.map((column, i) => {
        const key = columnKey(column);
        return (
          <ColumnView
            key={key}
            column={column}
            isFirst={i === 0}
            isLast={i === columns.length - 1}
            onMove={(step) => move(i, i + step)}
            onLive={() => change((all) => all.with(i, { ...column, live: !column.live }))}
            onRemove={() => remove(key)}
          />
        );
      })}
      <AddColumn columns={columns} onAdd={add} />
      <p role="status" className="sr-only">
        {said}
      </p>
    </div>
  );
}
