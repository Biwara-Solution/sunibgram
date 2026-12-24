import assert from 'node:assert/strict';
import { registerHooks } from 'node:module';
import { beforeEach, test } from 'node:test';

registerHooks({
  resolve: (name, context, next) =>
    next(name.startsWith('@/') ? new URL(`../${name.slice(2)}.ts`, import.meta.url).href : name, context),
});

const saved = new Map<string, string>();
Object.assign(globalThis, {
  window: globalThis,
  localStorage: {
    getItem: (key: string) => saved.get(key) ?? null,
    setItem: (key: string, value: string) => saved.set(key, value),
    removeItem: (key: string) => saved.delete(key),
  },
});

const { api } = await import('../lib/api.ts');
const { useAuthStore } = await import('../stores/authStore.ts');

const token = (name: string) =>
  `h.${btoa(JSON.stringify({ user_id: 1, username: name, email: 'a@example.com', role_id: 1, role_name: 'user' }))}.s`;
const [old, fresh] = [token('old'), token('fresh')];

let asked: string[];
/** The server knows only the fresh token. `renewal` is what it says when the old one is renewed. */
function serverSays(renewal: () => Response) {
  asked = [];
  globalThis.fetch = async (url, options) => {
    asked.push(String(url));
    if (String(url) === '/auth/refresh') return renewal();
    const sent = new Headers(options?.headers).get('Authorization');
    return sent === `Bearer ${fresh}` ? Response.json({ ok: true }) : Response.json({ message: 'unauthorized' }, { status: 401 });
  };
}
const renewals = () => asked.filter((url) => url === '/auth/refresh').length;

beforeEach(() => useAuthStore.getState().setToken(old));

test('requests that fail together renew the token once and are sent again', async () => {
  serverSays(() => Response.json({ authenticated: true, access_token: fresh }));
  const answers = await Promise.all([api.get('/a', old), api.get('/b', old), api.get('/c', old)]);
  assert.deepEqual(answers, [{ ok: true }, { ok: true }, { ok: true }]);
  assert.equal(renewals(), 1);
  assert.equal(useAuthStore.getState().token, fresh);
});

test('a server that cannot renew now signs nobody out', async () => {
  serverSays(() => Response.json({ transient: true }, { status: 503 }));
  await assert.rejects(api.get('/a', old), { status: 0 });
  assert.equal(useAuthStore.getState().token, old);
  assert.equal(useAuthStore.getState().isAuthenticated, true);
});

test('an ended session signs out', async () => {
  serverSays(() => Response.json({ revoked: true }, { status: 401 }));
  await assert.rejects(api.get('/a', old), { status: 401 });
  assert.equal(useAuthStore.getState().token, null);
  assert.equal(useAuthStore.getState().ended, true);
});
