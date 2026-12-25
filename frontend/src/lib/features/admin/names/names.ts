import type { NamedItem, NamedList } from './api.ts';
import type { Column } from '#lib/features/admin/list.ts';

export interface NamesProps {
  title: string;
  text?: string;
  list: NamedList;
  /** The part of the query key that names this list. */
  id: string;
  /** One and many: ['faculty', 'faculties']. */
  name: [string, string];
  search: string;
  /** The column between the name and the buttons. */
  about: Pick<Column<NamedItem>, 'title' | 'width' | 'text'>;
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
