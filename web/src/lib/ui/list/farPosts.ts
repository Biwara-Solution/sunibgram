// DESIGN.md: keep about 20 posts in the page. A post far from the screen gives way to an empty box of
// its own height. shortcut: the browser's "find in page" sees only the posts near the screen, the
// same limit as other long feeds; add a search of the list if readers ask for it.
type Show = (height: number | undefined) => void;

const slots = new WeakMap<Element, Show>();
/** One for each box that scrolls: the page, or a column. */
const observers = new Map<Element | null, IntersectionObserver>();

/** What a reader would lose if the post went away. */
function isInUse(slot: HTMLElement): boolean {
  return (
    !!slot.dataset.keep ||
    slot.contains(document.activeElement) ||
    !!slot.querySelector('textarea, [role=menu]') ||
    // A window of a post lies outside it, and nothing scrolls while one is open.
    !!document.querySelector('dialog[open]') ||
    [...slot.querySelectorAll('video')].some((video) => !video.paused)
  );
}

/** Calls `show` with a height when the post is far away, and with nothing when it is near again. */
export function watchFar(slot: HTMLElement, show: Show): () => void {
  const root = slot.closest('.board-scroll');
  let observer = observers.get(root);
  if (!observer) {
    observer = new IntersectionObserver(
      (entries) => {
        for (const { target, isIntersecting, boundingClientRect } of entries) {
          if (isIntersecting) slots.get(target)?.(undefined);
          else if (!isInUse(target as HTMLElement)) slots.get(target)?.(boundingClientRect.height);
        }
      },
      // Two screens above and below stay.
      { root, rootMargin: '200% 0px' },
    );
    observers.set(root, observer);
  }
  slots.set(slot, show);
  observer.observe(slot);
  return () => observer.unobserve(slot);
}
