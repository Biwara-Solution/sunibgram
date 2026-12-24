import assert from 'node:assert/strict';
import { registerHooks } from 'node:module';
import { mock, test } from 'node:test';

registerHooks({
  resolve: (name, context, next) =>
    next(name.startsWith('@/') ? new URL(`../${name.slice(2)}.ts`, import.meta.url).href : name, context),
});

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
  WebSocket: FakeSocket,
});
mock.timers.enable({ apis: ['setTimeout'] });

const { openLiveSocket } = await import('../lib/liveSocket.ts');
const { useAuthStore } = await import('../stores/authStore.ts');

test('a dropped connection comes back, reads what was missed, and stays closed after leaving', async () => {
  useAuthStore.setState({ token: 't' });
  let returned = 0;
  const leave = openLiveSocket(() => {}, () => returned++);
  sockets[0].open();
  assert.equal(returned, 1);

  sockets[0].close();
  mock.timers.tick(5_000);
  await Promise.resolve();
  assert.equal(sockets.length, 2, 'it connects again within five seconds');
  sockets[1].open();
  assert.equal(returned, 2);

  leave();
  mock.timers.tick(60_000);
  await Promise.resolve();
  assert.equal(sockets.length, 2);
});
