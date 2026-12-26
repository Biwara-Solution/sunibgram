let backAt = 0;
if (typeof window !== 'undefined') window.addEventListener('popstate', () => (backAt = Date.now()));

/** True right after the Back or Forward button, so a list can keep its posts and its place. */
export function cameBack(): boolean {
  return Date.now() - backAt < 1500;
}
