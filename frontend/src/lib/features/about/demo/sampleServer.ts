import type { ChatMessage } from '#lib/features/messages/room.ts';
import type { FeedAuthor } from '#lib/features/posts/post.ts';
import { write } from './answersChats.ts';
import { ANSWERS } from './sampleAnswers.ts';
import { ME } from './samplePeople.ts';
import { look } from './sampleState.ts';

/**
 * Answers in place of the server, inside the frame of the demo only. The app itself does not know.
 * The answers have the types of the app, so `npm run check` fails here when the API changes.
 */
export const setTheme = (to: typeof look.theme) => {
  look.theme = to;
  document.documentElement.dataset.theme = to;
};

let live: SampleSocket | undefined;
const push = (event: string, data: unknown) => live?.onmessage?.({ data: JSON.stringify({ event, data }) });

/** Someone else in a chat: first the typing, then the message. */
export const types = (room_id: number, who: FeedAuthor) => push('typing:start', { room_id, user_id: who.id });
export const says = (room_id: number, who: FeedAuthor, text: string | null, more?: Partial<ChatMessage>) =>
  push('message:new', write(room_id, who, text, more));

class SampleSocket {
  static OPEN = 1;
  readyState = 0;
  onopen?: () => void;
  onclose?: () => void;
  onmessage?: (event: { data: string }) => void;
  constructor() {
    // eslint-disable-next-line @typescript-eslint/no-this-alias -- the newest connection is the one that hears
    live = this;
    setTimeout(() => {
      this.readyState = 1;
      this.onopen?.();
    });
  }
  send() {}
  close() {
    this.readyState = 3;
  }
}

const token = `x.${btoa(JSON.stringify({ user_id: ME.id, username: ME.username, email: 'sample', role_id: 1, role_name: 'student' }))}.x`;

/** Nothing leaves this frame, and nothing of a real member is read or changed. */
export function contain() {
  // The demo comes by here before every round.
  if (window.WebSocket === (SampleSocket as unknown)) return;
  const memory = new Map<string, string>([['day-post-explained', '1']]);
  const storage = {
    getItem: (key: string) => memory.get(key) ?? null,
    setItem: (key: string, value: string) => void memory.set(key, value),
    removeItem: (key: string) => void memory.delete(key),
  };
  Object.defineProperty(window, 'localStorage', { value: storage });
  Object.defineProperty(window, 'WebSocket', { value: SampleSocket });
  // Lists draw what is on the screen of the app, not what the page around the frame shows of it.
  const Observer = window.IntersectionObserver;
  window.IntersectionObserver = class extends Observer {
    constructor(seen: IntersectionObserverCallback, options?: IntersectionObserverInit) {
      super(seen, { ...options, root: options?.root ?? document });
    }
  };
  // The page around the frame keeps its focus and its place.
  HTMLElement.prototype.focus = () => {};
  // The browser gives a new window the keyboard focus, and so takes it from the page around the frame.
  const { showModal } = HTMLDialogElement.prototype;
  HTMLDialogElement.prototype.showModal = function () {
    this.inert = true;
    showModal.call(this);
    this.inert = false;
  };
  Element.prototype.scrollIntoView = () => {};
  window.history.back = () => {};
  // The frame keeps its own address. With one of the app, Back in the browser would open that page in the frame.
  const stay = window.history.replaceState.bind(window.history);
  window.history.pushState = window.history.replaceState = (state) => stay(state, '');
  // The only sound in the demo is a voice note without a sound. Muted, so the browser lets it play.
  const play = HTMLMediaElement.prototype.play;
  HTMLMediaElement.prototype.play = function () {
    this.muted = true;
    return play.call(this);
  };
  window.fetch = async (address, options) => {
    const url = new URL(String(address), 'https://sample.invalid');
    const path = url.pathname.replace(/^\/api\//, '');
    if (path === 'auth/refresh') return Response.json({ access_token: token });
    const method = options?.method ?? 'GET';
    // A save that is done at once leaves its button on "Posting", and no server is that fast.
    if (method !== 'GET') await new Promise((done) => setTimeout(done, 150));
    const found = ANSWERS.find(([verb, pattern]) => verb === method && pattern.test(path));
    const [, key = '', other] = found?.[1].exec(path) ?? [];
    const form = options?.body instanceof FormData ? options.body : undefined;
    const body = typeof options?.body === 'string' ? (JSON.parse(options.body) as Record<string, unknown>) : {};
    const answer = found?.[2]({ id: Number(key), other: Number(other), key, query: url.searchParams, form, body });
    // A copy, because the app keeps what it gets.
    return Response.json(answer ?? (method === 'GET' ? { data: [], meta: {} } : { message: 'ok' }));
  };
}
