import { renewSession } from '@/lib/auth/session';
import { useAuthStore } from '@/stores/authStore';

export interface LiveEvent {
  event: string;
  data: unknown;
}

const FIRST_WAIT_MS = 500;
const LONGEST_WAIT_MS = 30_000;

const base = (process.env.NEXT_PUBLIC_SOCKET_URL || process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080')
  .replace(/^http/, 'ws')
  .replace(/\/$/, '');

let socket: WebSocket | null = null;

/** Tells the others in the room that the reader types. Lost when offline, which is fine. */
export function sendTyping(roomId: number, typing: boolean) {
  if (socket?.readyState !== WebSocket.OPEN) return;
  socket.send(JSON.stringify({ event: typing ? 'typing:start' : 'typing:stop', room_id: roomId }));
}

/**
 * Keeps one connection open for the whole app and connects again when it drops. onReturn runs
 * after each new connection but the first, because events in between were missed.
 */
export function openLiveSocket(onEvent: (event: LiveEvent) => void, onReturn: () => void) {
  let stopped = false;
  let openedBefore = false;
  let attempt = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const connect = () => {
    clearTimeout(timer);
    const token = useAuthStore.getState().token;
    if (stopped || !token || (socket && socket.readyState <= WebSocket.OPEN)) return;
    const current = new WebSocket(`${base}/ws`, ['sunibgram.access.v1', token]);
    socket = current;
    let opened = false;

    current.onopen = () => {
      if (stopped) return current.close(1000);
      opened = true;
      attempt = 0;
      if (openedBefore) onReturn();
      openedBefore = true;
    };
    current.onmessage = ({ data }: MessageEvent<string>) => {
      if (!stopped) onEvent(JSON.parse(data) as LiveEvent);
    };
    current.onclose = () => {
      if (socket === current) socket = null;
      if (stopped) return;
      // Half of the wait is random, so a server restart does not bring everyone back at once.
      const wait = Math.min(LONGEST_WAIT_MS, FIRST_WAIT_MS * 2 ** attempt++);
      clearTimeout(timer);
      timer = setTimeout(async () => {
        // A refused connection looks the same as an expired token, so renew before trying again.
        if (!opened && (await renewSession()).status === 'revoked') return;
        connect();
      }, wait / 2 + Math.random() * (wait / 2));
    };
  };

  const connectNow = () => {
    if (document.visibilityState !== 'visible') return;
    attempt = 0;
    connect();
  };
  window.addEventListener('online', connectNow);
  document.addEventListener('visibilitychange', connectNow);
  connect();

  return () => {
    stopped = true;
    clearTimeout(timer);
    window.removeEventListener('online', connectNow);
    document.removeEventListener('visibilitychange', connectNow);
    // Closing while it connects logs a browser error, so onopen closes that one.
    if (socket?.readyState === WebSocket.OPEN) socket.close(1000);
    socket = null;
  };
}
