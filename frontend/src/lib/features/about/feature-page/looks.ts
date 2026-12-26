import type { SceneName } from '#lib/features/about/demo/scenes.ts';

export type Look = 'wide' | 'left' | 'right';

/** The first demo and the columns are wide. The others change sides. */
export function looks(scenes: (SceneName | undefined)[]): Look[] {
  let side: Look = 'left';
  return scenes.map((scene, i) => {
    if (!scene || i === 0 || scene === 'columns') return 'wide';
    side = side === 'left' ? 'right' : 'left';
    return side;
  });
}
