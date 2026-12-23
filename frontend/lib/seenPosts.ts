import { markSeen, type SeenPost } from '@/lib/services/threads';
import { useAuthStore } from '@/stores/authStore';

// The feed needs to know which posts were on screen and for how long, so it does not repeat them.
// A post counts once per visit, and only while the app is open in front of the reader.
const VISIT_MS = 30 * 60_000;
const SEND_EVERY_MS = 10_000;
const MAX_PER_REQUEST = 50;

const onScreen = new Map<number, number>(); // post, since when
const counted = new Map<number, number>(); // post, when it was counted
const waiting: SeenPost[] = [];
let timer: ReturnType<typeof setTimeout> | undefined;
let observer: IntersectionObserver | undefined;

function send(keepalive = false) {
  clearTimeout(timer);
  timer = undefined;
  const token = useAuthStore.getState().token;
  while (token && waiting.length > 0) {
    // Losing one of these only means the feed may show a post once more.
    markSeen(waiting.splice(0, MAX_PER_REQUEST), token, keepalive).catch(() => {});
  }
}

function leave(id: number) {
  const since = onScreen.get(id);
  if (since === undefined) return;
  onScreen.delete(id);
  const now = Date.now();
  if (now - (counted.get(id) ?? 0) < VISIT_MS) return;
  counted.set(id, now);
  waiting.push({ id, seconds: Math.floor((now - since) / 1000) });
  timer ??= setTimeout(send, SEND_EVERY_MS);
}

function getObserver() {
  if (observer) return observer;
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState !== 'hidden') return;
    [...onScreen.keys()].forEach(leave);
    send(true);
  });
  observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        const id = Number((entry.target as HTMLElement).dataset.postId);
        const visible =
          entry.intersectionRatio >= 0.5 ||
          entry.intersectionRect.height >= (entry.rootBounds?.height ?? Infinity) / 2;
        if (!visible) leave(id);
        else if (!onScreen.has(id)) onScreen.set(id, Date.now());
      }
    },
    { threshold: [0, 0.25, 0.5, 0.75, 1] }
  );
  return observer;
}

/** Starts watching a post. Returns the function that stops it. */
export function watchPost(element: HTMLElement) {
  const watcher = getObserver();
  watcher.observe(element);
  return () => {
    watcher.unobserve(element);
    leave(Number(element.dataset.postId));
  };
}
