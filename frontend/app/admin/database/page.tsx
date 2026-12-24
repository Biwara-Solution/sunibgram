'use client';

import { useState } from 'react';
import { List } from '@/components/admin/List';
import { Card, Head, Sheet } from '@/components/admin/parts';
import { useAdminNames } from '@/hooks/useAdmin';
import { getTables, type SchemaColumn, type SchemaTable } from '@/lib/services/admin';

function describe(c: SchemaColumn) {
  const parts = [c.type];
  if (c.is_pk) parts.push('key');
  else if (c.is_unique) parts.push('unique');
  if (c.nullable) parts.push('can be empty');
  if (c.fk_table) parts.push(`points to ${c.fk_table}.${c.fk_column}`);
  return parts.join(', ');
}

export default function AdminDatabasePage() {
  const [open, setOpen] = useState<SchemaTable>();
  return (
    <>
      <Head title="Database" text="A list of tables for developers. Nothing can be changed here." />
      <List
        list={useAdminNames('tables', getTables, (t) => `${t.name} ${t.about}`)}
        name={['table', 'tables']}
        search="Search tables"
        rowKey={(t) => t.name}
        empty="The database has no tables yet."
        columns={[
          {
            title: 'Table',
            width: 36,
            cell: (t) => (
              <button type="button" className="adm-open" onClick={() => setOpen(t)}>
                {/* A long name breaks after an underscore. */}
                {t.name.split(/(?<=_)/).map((part) => (
                  <span key={part}>
                    {part}
                    <wbr />
                  </span>
                ))}
              </button>
            ),
          },
          { title: 'What it holds', width: 46, cell: (t) => t.about },
          { title: 'Columns', width: 18, wide: true, cell: (t) => t.columns.length },
        ]}
      />
      {open && (
        <Sheet title={open.name} text={open.about} onClose={() => setOpen(undefined)}>
          <Card title="Columns" facts={open.columns.map((c) => [c.name, describe(c)])} />
          {open.referenced_by.length > 0 && (
            <Card title="Used by" facts={open.referenced_by.map((r) => [`${r.from_table}.${r.from_column}`, `points to ${r.to_column}`])} />
          )}
        </Sheet>
      )}
    </>
  );
}
