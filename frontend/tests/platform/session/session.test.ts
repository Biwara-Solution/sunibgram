import assert from 'node:assert/strict';
import { beforeEach, test } from 'vitest';

const saved = new Map<string, string>();
Object.assign(globalThis, {
  window: globalThis,
  localStorage: {
    getItem: (key: string) => saved.get(key) ?? null,
    setItem: (key: string, value: string) => saved.set(key, value),
    removeItem: (key: string) => saved.delete(key),
  },
});

const { api } = await import('#lib/platform/api/api.ts');
const { auth } = await import('#lib/platform/session/auth.svelte.ts');

const token = (name: string) =>
  `h.${btoa(JSON.stringify({ user_id: 1, username: name, email: 'a@example.com', role_id: 1, role_name: 'user' }))}.s`;
const [old, fresh] = [token('old'), token('fresh')];

let asked: string[];
let renewalSignal: AbortSignal | null | undefined;
/** The server knows only the fresh token. `renewal` is what it says when the old one is renewed. */
function serverSays(renewal: () => Response) {
  asked = [];
  globalThis.fetch = async (url, options) => {
    asked.push(String(url));
    if (String(url) === '/api/auth/refresh') {
      renewalSignal = options?.signal;
      return renewal();
    }
    const sent = new Headers(options?.headers).get('Authorization');
    return sent === `Bearer ${fresh}` ? Response.json({ ok: true }) : Response.json({ message: 'unauthorized' }, { status: 401 });
  };
}
const renewals = () => asked.filter((url) => url === '/api/auth/refresh').length;

beforeEach(() => auth.signIn(old));

test('requests that fail together renew the token once and are sent again', async () => {
  serverSays(() => Response.json({ access_token: fresh }));
  const answers = await Promise.all([api.get('/a', old), api.get('/b', old), api.get('/c', old)]);
  assert.deepEqual(answers, [{ ok: true }, { ok: true }, { ok: true }]);
  assert.equal(renewals(), 1);
  assert.ok(renewalSignal, 'a renewal that never answers would hold up every request');
  assert.equal(auth.token, fresh);
});

test('a server that cannot renew now signs nobody out', async () => {
  serverSays(() => Response.json({ code: 'server_error' }, { status: 503 }));
  await assert.rejects(api.get('/a', old), { status: 0 });
  assert.equal(auth.token, old);
  assert.ok(auth.user);
});

test('an ended session signs out', async () => {
  serverSays(() => Response.json({ access_token: null }));
  await assert.rejects(api.get('/a', old), { status: 401 });
  assert.equal(auth.token, null);
  assert.equal(auth.ended, true);
});
