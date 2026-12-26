import { auth } from '#lib/platform/session/auth.svelte.ts';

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

const STORED = 'columns';
const FIRST: Column[] = [{ kind: 'for-you' }, { kind: 'following' }, { kind: 'activity' }];

function stored(): Record<number, Column[]> {
  try {
    return JSON.parse(localStorage.getItem(STORED) ?? '{}') as Record<number, Column[]>;
  } catch {
    return {};
  }
}

class Columns {
  // shortcut: the columns stay on this device, move them to the server when people ask for them on a second one.
  #byUser = $state.raw(stored());

  get all(): Column[] {
    return this.#byUser[auth.user?.id ?? 0] ?? FIRST;
  }

  change(to: (columns: Column[]) => Column[]) {
    this.#byUser = { ...this.#byUser, [auth.user?.id ?? 0]: to(this.all).slice(0, MAX_COLUMNS) };
    try {
      localStorage.setItem(STORED, JSON.stringify(this.#byUser));
    } catch {
      // Private windows can refuse storage. The columns stay for this visit.
    }
  }
}

export const columns = new Columns();
