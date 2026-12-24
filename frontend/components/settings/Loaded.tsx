'use client';

import type { ReactNode } from 'react';
import type { UseQueryResult } from '@tanstack/react-query';
import { AlertTriangle } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';

interface LoadedProps<T> {
  query: UseQueryResult<T>;
  children: (data: T) => ReactNode;
}

/** The rows of a settings page, once the server said what is chosen now. */
export function Loaded<T>({ query, children }: LoadedProps<T>) {
  if (query.data !== undefined) return children(query.data);
  if (query.isError) {
    return (
      <Empty icon={<AlertTriangle size={26} />} title="Couldn't load your settings">
        <button type="button" className="button is-solid" onClick={() => void query.refetch()}>
          Try again
        </button>
      </Empty>
    );
  }
  return (
    <div role="status" aria-label="Loading your settings" className="edit-profile">
      {[200, 260, 160].map((width) => (
        <span key={width} className="bone" style={{ width, height: 18 }} />
      ))}
    </div>
  );
}
