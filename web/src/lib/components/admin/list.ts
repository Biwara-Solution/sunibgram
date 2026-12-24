import type { Snippet } from 'svelte';

export interface Column<T> {
  title: string;
  /** Percent of the table. */
  width: number;
  /** Left out on a phone, where the first column has to tell enough. */
  wide?: boolean;
  /** Plain words. Use `cell` for anything with markup. */
  text?: (row: T) => string | number | undefined;
  cell?: Snippet<[T]>;
}
