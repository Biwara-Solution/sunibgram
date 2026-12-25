import assert from 'node:assert/strict';
import { test, vi } from 'vitest';

const sockets: FakeSocket[] = [];
class FakeSocket {
  static OPEN = 1;
  readyState = 0;
  onopen?: () => void;
  onclose?: () => void;
  onmessage?: (message: { data: string }) => void;
  constructor() {
    sockets.push(this);
  }
  open() {
    this.readyState = 1;
    this.onopen?.();
  }
  close() {
    if (this.readyState === 3) return;
    this.readyState = 3;
    this.onclose?.();
  }
}
const page = new EventTarget();
const localStorage = { getItem: () => null, setItem: () => {}, removeItem: () => {} };
Object.assign(globalThis, {
  window: Object.assign(new EventTarget(), { localStorage }),
  document: Object.assign(page, { visibilityState: 'visible' }),
  localStorage,
  location: { origin: 'http://localhost' },
  WebSocket: FakeSocket,
});
vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout', 'Date'] });

const { openLiveSocket } = await import('#lib/platform/live/liveSocket.ts');
const { auth } = await import('#lib/platform/session/auth.svelte.ts');

test('a dropped connection comes back, reads what was missed, and stays closed after leaving', async () => {
  auth.token = 't';
  let returned = 0;
  const leave = openLiveSocket(() => {}, () => returned++);
  sockets[0].open();
  assert.equal(returned, 1);

  sockets[0].close();
  await vi.advanceTimersByTimeAsync(5_000);
  assert.equal(sockets.length, 2, 'it connects again within five seconds');
  sockets[1].open();
  assert.equal(returned, 2);

  leave();
  await vi.advanceTimersByTimeAsync(60_000);
  assert.equal(sockets.length, 2);
});

test('a tab that was closed because too many are open waits until somebody looks at it', async () => {
  auth.token = 't';
  sockets.length = 0;
  const leave = openLiveSocket(() => {}, () => {});
  sockets[0].open();
  sockets[0].onmessage!({ data: '{"event":"replaced"}' });
  sockets[0].close();
  await vi.advanceTimersByTimeAsync(60_000);
  assert.equal(sockets.length, 1);
  document.dispatchEvent(new Event('visibilitychange'));
  assert.equal(sockets.length, 2);
  leave();
});

test('another network, or a long time in the background, makes a new connection', async () => {
  auth.token = 't';
  sockets.length = 0;
  let returned = 0;
  const leave = openLiveSocket(() => {}, () => returned++);
  const look = (visibilityState: string) => {
    Object.assign(page, { visibilityState });
    page.dispatchEvent(new Event('visibilitychange'));
  };
  sockets[0].open();

  look('hidden');
  await vi.advanceTimersByTimeAsync(10_000);
  look('visible');
  assert.equal(sockets.length, 1, 'a short look away keeps the connection');

  look('hidden');
  await vi.advanceTimersByTimeAsync(61_000);
  look('visible');
  assert.equal(sockets.length, 2);
  assert.equal(sockets[0].readyState, 3, 'the old one is closed');
  sockets[1].open();
  assert.equal(returned, 2, 'and what was missed is read');

  window.dispatchEvent(new Event('online'));
  assert.equal(sockets.length, 3);
  sockets[2].open();
  await vi.advanceTimersByTimeAsync(60_000);
  assert.equal(sockets.length, 3, 'closing the old one starts no other');
  leave();
});
