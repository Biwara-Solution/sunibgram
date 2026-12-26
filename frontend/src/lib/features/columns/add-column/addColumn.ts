import type { Column } from '#lib/features/columns/columns.svelte.ts';

export interface AskProps {
  onAdd: (column: Column) => void;
  onClose: () => void;
}
