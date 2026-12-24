import type { Column } from '#lib/stores/columns.svelte.ts';

export interface AskProps {
  onAdd: (column: Column) => void;
  onClose: () => void;
}
