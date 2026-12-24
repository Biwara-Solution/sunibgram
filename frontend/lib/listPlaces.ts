// React takes the title bar out of the page before it cleans up the list under it. The list has then
// already moved, so the page asks every list to save its place first.

const lists = new Set<() => void>();
const saved = new Set<() => void>();

/** Returns the function for when the list goes away. */
export function watchPlace(save: () => void): () => void {
  lists.add(save);
  return () => {
    lists.delete(save);
    if (!saved.has(save)) save();
  };
}

export function saveListPlaces() {
  for (const save of lists) {
    save();
    saved.add(save);
  }
  // The page and its lists go away in one step.
  queueMicrotask(() => saved.clear());
}
