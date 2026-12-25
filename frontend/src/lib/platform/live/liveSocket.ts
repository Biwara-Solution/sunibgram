import { renewSession } from '#lib/platform/session/session.ts';
import { auth } from '#lib/platform/session/auth.svelte.ts';

export interface LiveEvent {
  event: string;
  data: unknown;
}

const FIRST_WAIT_MS = 5_000;
const LONGEST_WAIT_MS = 30_000;
/** After this long in the background the connection can be dead without the browser knowing. */
const HIDDEN_MS = 60_000;

const address = () => `${location.origin.replace(/^http/, 'ws')}/ws`;

let socket: WebSocket | null = null;

/** Tells the others in the room that the reader types. Lost when offline, which is fine. */
export function sendTyping(roomId: number, typing: boolean) {
  if (socket?.readyState !== WebSocket.OPEN) return;
  socket.send(JSON.stringify({ event: typing ? 'typing:start' : 'typing:stop', room_id: roomId }));
}

/**
 * Keeps one connection open for the whole app and connects again when it drops. onReturn runs
 * after each connection, the first included: something may have happened since the lists loaded.
 */
export function openLiveSocket(onEvent: (event: LiveEvent) => void, onReturn: () => void) {
  let stopped = false;
  let attempt = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const connect = () => {
    clearTimeout(timer);
    const token = auth.token;
    if (stopped || !token || (socket && socket.readyState <= WebSocket.OPEN)) return;
    const current = new WebSocket(address(), ['sunibgram.access.v1', token]);
    socket = current;
    let opened = false;

    current.onopen = () => {
      if (stopped) return current.close(1000);
      opened = true;
      attempt = 0;
      onReturn();
    };
    current.onmessage = ({ data }: MessageEvent<string>) => {
      const event = JSON.parse(data) as LiveEvent;
      // The reader has too many tabs open. This one connects again when they look at it.
      if (event.event === 'replaced') socket = null;
      else if (!stopped) onEvent(event);
    };
    current.onclose = () => {
      if (socket !== current) return; // another one took its place, or the reader left
      socket = null;
      // All of the wait is random, so a server restart spreads everyone over the first seconds.
      // Each failed try doubles the range, up to the limit.
      const wait = Math.random() * Math.min(LONGEST_WAIT_MS, FIRST_WAIT_MS * 2 ** attempt++);
      clearTimeout(timer);
      timer = setTimeout(async () => {
        // A refused connection looks the same as an expired token, so renew before trying again.
        if (!opened && (await renewSession()).status === 'revoked') return;
        connect();
      }, wait);
    };
  };

  let hiddenAt = Date.now();
  let doubtful = false;
  const connectNow = () => {
    if (document.visibilityState !== 'visible') return;
    attempt = 0;
    if (doubtful && socket?.readyState === WebSocket.OPEN) {
      const old = socket;
      socket = null;
      old.close(1000);
    }
    doubtful = false;
    connect();
  };
  const onOnline = () => {
    doubtful = true; // the network is another one now
    connectNow();
  };
  const onVisibility = () => {
    if (document.visibilityState !== 'visible') hiddenAt = Date.now();
    else if (Date.now() - hiddenAt > HIDDEN_MS) doubtful = true;
    connectNow();
  };
  window.addEventListener('online', onOnline);
  document.addEventListener('visibilitychange', onVisibility);
  connect();

  return () => {
    stopped = true;
    clearTimeout(timer);
    window.removeEventListener('online', onOnline);
    document.removeEventListener('visibilitychange', onVisibility);
    // Closing while it connects logs a browser error, so onopen closes that one.
    if (socket?.readyState === WebSocket.OPEN) socket.close(1000);
    socket = null;
  };
}
