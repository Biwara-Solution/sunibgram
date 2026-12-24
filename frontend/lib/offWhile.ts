import type { MouseEvent } from 'react';

/**
 * For a button that must not act for now, for example while it saves. `disabled` would drop the
 * keyboard focus, so the click stops here instead, also the one that Enter makes in a form.
 * The second click of a double click is ignored, because it can come before the button knows.
 */
export const offWhile = (off: boolean) => ({
  'aria-disabled': off || undefined,
  onClickCapture: (e: MouseEvent) => {
    if (!off && e.detail <= 1) return;
    e.preventDefault();
    e.stopPropagation();
  },
});
