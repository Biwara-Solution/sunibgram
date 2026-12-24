import { create } from 'zustand';
import { persist } from 'zustand/middleware';

export type ColumnKind =
  | 'for-you' | 'following' | 'activity' | 'faculty' | 'feed' | 'search' | 'profile' | 'saved' | 'liked' | 'insights';

export interface Column {
  kind: ColumnKind;
  /** The id of the feed or the person, or the words of the search. */
  value?: string;
  /** The name of the feed or the person. */
  name?: string;
  /** Loads new posts by itself. */
  live?: boolean;
}

export const MAX_COLUMNS = 5;
export const columnKey = ({ kind, value }: Column) => `${kind}:${value ?? ''}`;

const FIRST: Column[] = [{ kind: 'for-you' }, { kind: 'following' }, { kind: 'activity' }];

interface ColumnsStore {
  // shortcut: the columns stay on this device, move them to the server when people ask for them on a second one.
  byUser: Record<number, Column[]>;
  change: (userId: number, to: (columns: Column[]) => Column[]) => void;
}

const useColumnsStore = create<ColumnsStore>()(
  persist(
    (set) => ({
      byUser: {},
      change: (userId, to) =>
        set(({ byUser }) => ({ byUser: { ...byUser, [userId]: to(byUser[userId] ?? FIRST).slice(0, MAX_COLUMNS) } })),
    }),
    { name: 'columns' },
  ),
);

export function useColumns(userId: number) {
  const columns = useColumnsStore((s) => s.byUser[userId]) ?? FIRST;
  const change = useColumnsStore((s) => s.change);
  return { columns, change: (to: (columns: Column[]) => Column[]) => change(userId, to) };
}
