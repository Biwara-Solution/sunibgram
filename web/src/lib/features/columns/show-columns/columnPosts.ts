import type { Column } from '#lib/features/columns/columns.svelte.ts';

export type PostColumn = Exclude<Column['kind'], 'activity' | 'insights'>;

/** Saved and Liked change only by what the reader does. */
export const canBeLive = (kind: Column['kind']) => !['activity', 'insights', 'saved', 'liked'].includes(kind);
