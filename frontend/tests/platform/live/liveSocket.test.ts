import assert from 'node:assert/strict';
import { test, vi } from 'vitest';

const sockets: FakeSocket[] = [];
class FakeSocket {
  static OPEN = 1;
  readyState = 0;
  onopen?: () => void;
  onclose?: () => void;
  constructor() {
    sockets.push(this);
  }
  open() {
    this.readyState = 1;
    this.onopen?.();
  }
  close() {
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
vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] });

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
