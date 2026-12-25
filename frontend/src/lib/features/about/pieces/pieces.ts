import type { Language } from '#lib/features/about/language/language.ts';
import sizes from './sizes.json' with { type: 'json' };

/** The pieces of the app that the pages show, taken from the running demo. */
export type PieceName = keyof typeof sizes;
interface Size {
  width: number;
  height: number;
  /** Where the numbers go, in percent from the left and the top. */
  marks?: number[][];
}
export const sizeOf = (name: PieceName, language: Language): Size => sizes[name][language];
