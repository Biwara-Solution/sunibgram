// Students who use the app: they open the feed, scroll, read, like, answer and write messages, with a
// pause in between. Each also holds a live connection. See README.md for how to run it.
import http from 'k6/http';
import crypto from 'k6/crypto';
import encoding from 'k6/encoding';
import exec from 'k6/execution';
import { check, sleep } from 'k6';
import { Counter, Rate } from 'k6/metrics';
import { WebSocket } from 'k6/websockets';

// More servers, with a comma between them, share the students as a load balancer would.
const HOSTS = (__ENV.HOST || '127.0.0.1:8090').split(',');
const host = (id) => HOSTS[id % HOSTS.length];
const N = Number(__ENV.STUDENTS || 300);
const HOLD = __ENV.HOLD || '1m';
const SOCKETS = 50;

const plans = {
  steady: [{ duration: __ENV.RAMP || '20s', target: N }, { duration: HOLD, target: N }],
  // Everybody opens the app after the same announcement.
  rush: [{ duration: '15s', target: 100 }, { duration: '5s', target: N }, { duration: HOLD, target: N }],
  climb: [1000, 2000, 3000, 4000, 5000].flatMap((target) => [{ duration: '10s', target }, { duration: '15s', target }]),
};
const stages = plans[__ENV.PLAN || 'steady'];
const arrival = stages.slice(0, -1).reduce((ms, s) => ms + 1000 * Number(s.duration.replace('s', '')), 0);

export const options = {
  scenarios: {
    students: { executor: 'ramping-vus', exec: 'student', stages, gracefulRampDown: '5s', gracefulStop: '5s' },
    live: { executor: 'ramping-vus', exec: 'live', stages: stages.map((s) => ({ ...s, target: Math.ceil(s.target / SOCKETS) })), gracefulRampDown: '2s', gracefulStop: '2s' },
  },
  // "online" is the time after everybody arrived. The arrival is shown too, without a limit.
  thresholds: {
    'http_req_duration{kind:feed,phase:online}': ['p(95)<200'],
    'http_req_duration{kind:read,phase:online}': ['p(95)<500'],
    'http_req_duration{kind:write,phase:online}': ['p(95)<800'],
    'http_req_duration{kind:feed,phase:arriving}': ['p(95)<20000'],
    'http_req_duration{kind:read,phase:arriving}': ['p(95)<20000'],
    refused: ['rate<0.01'],
    live_dropped: ['count<1'],
  },
  summaryTrendStats: ['med', 'p(95)', 'p(99)', 'max', 'count'],
  discardResponseBodies: false,
};

const refused = new Rate('refused');
const dropped = new Counter('live_dropped');

const b64 = (v) => encoding.b64encode(v, 'rawurl');
let saved;
function token(id) {
  if (!saved || saved.until < Date.now()) saved = { until: Date.now() + 3000 * 1000, token: sign(id) };
  return saved.token;
}
function sign(id) {
  const now = Math.floor(Date.now() / 1000);
  const head = b64(JSON.stringify({ alg: 'HS256', typ: 'JWT' }));
  const body = b64(JSON.stringify({ user_id: id, username: `student_${id - 1000}`, email: `student${id - 1000}@binus.ac.id`, role_id: 1, role_name: 'user', sid: `load-${id}`, iss: 'sunibgram-api', iat: now, exp: now + 3600 }));
  return `${head}.${body}.${crypto.hmac('sha256', __ENV.JWT_SECRET, `${head}.${body}`, 'base64rawurl')}`;
}

const pick = (list) => list[Math.floor(Math.random() * list.length)];
const between = (a, b) => a + Math.random() * (b - a);
const uuid = () => 'xxxxxxxx-xxxx-4xxx-8xxx-xxxxxxxxxxxx'.replace(/x/g, () => Math.floor(Math.random() * 16).toString(16));

const multipart = (form) => `${Object.entries(form).map(([name, value]) => `--load\r\nContent-Disposition: form-data; name="${name}"\r\n\r\n${value}\r\n`).join('')}--load--\r\n`;

function call(me, method, path, kind, body, name) {
  const json = body && !body.form;
  const res = http.request(method, `http://${host(me)}/api${path}`, body ? (json ? JSON.stringify(body) : multipart(body.form)) : null, {
    headers: {
      Authorization: `Bearer ${token(me)}`,
      'X-Forwarded-For': `10.${(me >> 16) & 255}.${(me >> 8) & 255}.${me & 255}`,
      ...(json && { 'Content-Type': 'application/json' }),
      ...(body && body.form && { 'Content-Type': 'multipart/form-data; boundary=load', 'Idempotency-Key': uuid() }),
    },
    tags: { kind, phase: Date.now() - exec.scenario.startTime < arrival ? 'arriving' : 'online', name: name || `${method} ${path.split('?')[0]}` },
    timeout: '20s',
  });
  // A second like, or a post that is gone by now, is a normal answer.
  const ok = res.status > 0 && res.status < 500 && res.status !== 429 && res.status !== 401;
  refused.add(!ok, { status: String(res.status), name: name || path.split('?')[0] });
  return res;
}
const read = (res) => {
  try {
    return res.json();
  } catch {
    return {};
  }
};

// Only the students are numbered: the first 1000 numbers belong to the app itself.
const number = () => 1001 + (exec.vu.idInTest - 1) % 10000;
let me, feed, room;

function openFeed() {
  call(me, 'GET', '/notifications/new-count', 'read');
  call(me, 'GET', '/chats/unread', 'read');
  const first = read(call(me, 'GET', '/threads?limit=20', 'feed'));
  feed = { posts: first.data || [], cursor: first.meta && first.meta.next_cursor };
}

const actions = [
  [30, () => { // scroll
    if (!feed.cursor) return openFeed();
    const next = read(call(me, 'GET', `/threads?limit=20&cursor=${encodeURIComponent(feed.cursor)}`, 'feed'));
    feed = { posts: next.data || [], cursor: next.meta && next.meta.next_cursor };
  }],
  [12, () => feed.posts.length && call(me, 'POST', '/threads/seen', 'write', { posts: feed.posts.slice(0, 8).map((p) => ({ id: p.id, seconds: pick([0, 0, 3, 12]), from: 'for_you' })) })],
  [6, openFeed],
  [5, () => call(me, 'GET', '/threads/following?limit=20', 'read')],
  [10, () => {
    const post = pick(feed.posts);
    if (!post) return;
    call(me, 'GET', `/threads/${post.id}`, 'read', null, 'GET /threads/:id');
    call(me, 'GET', `/threads/${post.id}/chain`, 'read', null, 'GET /threads/:id/chain');
  }],
  [6, () => {
    const id = 1001 + Math.floor(10000 * Math.random() ** 2);
    call(me, 'GET', `/profile/${id}`, 'read', null, 'GET /profile/:id');
    call(me, 'GET', `/threads/user/${id}?limit=20`, 'read', null, 'GET /threads/user/:id');
  }],
  [5, () => call(me, 'GET', '/notifications', 'read')],
  [4, () => call(me, 'GET', `/explore/top?q=${pick(['exams', 'coffee', 'library', 'topic1', 'football'])}`, 'read')],
  [2, () => call(me, 'GET', `/explore/people?q=student_${Math.floor(Math.random() * 99)}`, 'read')],
  [3, () => call(me, 'GET', `/communities/${1 + Math.floor(Math.random() * 60)}/threads`, 'read', null, 'GET /communities/:id/threads')],
  [9, () => {
    const post = pick(feed.posts);
    if (!post) return;
    if (Math.random() < 0.8) call(me, 'POST', `/threads/${post.id}/like`, 'write', null, 'POST /threads/:id/like');
    else call(me, 'DELETE', `/threads/${post.id}/unlike`, 'write', null, 'DELETE /threads/:id/unlike');
  }],
  [1, () => call(me, 'POST', '/threads', 'write', { form: { content: `Load post ${uuid()} #topic${Math.ceil(Math.random() * 200)}` } })],
  [2, () => {
    const post = pick(feed.posts);
    if (post) call(me, 'POST', '/threads', 'write', { form: { content: `Load reply ${uuid()}`, parent_id: String(post.id) } }, 'POST /threads (reply)');
  }],
  [1, () => call(me, 'POST', `/users/${1001 + Math.floor(Math.random() * 10000)}/follow`, 'write', null, 'POST /users/:id/follow')],
  [4, () => { // message with a neighbour
    call(me, 'GET', '/chats/rooms', 'read');
    if (!room) {
      const mate = me % 2 ? me + 1 : me - 1;
      room = read(call(me, 'POST', '/chats/rooms/private', 'write', { target_user_id: mate })).room_id;
    }
    if (!room) return;
    call(me, 'GET', `/chats/rooms/${room}/messages?limit=40`, 'read', null, 'GET /chats/rooms/:id/messages');
    call(me, 'POST', `/chats/rooms/${room}/messages`, 'write', { form: { message: `Load message ${uuid()}` } }, 'POST /chats/rooms/:id/messages');
  }],
];
const all = actions.reduce((sum, [n]) => sum + n, 0);

export function student() {
  if (!me) {
    me = number();
    openFeed();
  }
  sleep(between(2, 8));
  let n = Math.random() * all;
  for (const [weight, act] of actions) {
    if ((n -= weight) < 0) return void act();
  }
}

// One worker of k6 holds many connections: a worker for each would need more memory than the server.
export function live() {
  const first = (exec.vu.idInTest % 1000) * SOCKETS;
  for (let n = 0; n < SOCKETS; n++) connect(1001 + (first + n) % 10000);
}

// On another server than the requests of the same student, when there are more.
function connect(id) {
  const ws = new WebSocket(`ws://${host(id + 1)}/ws`, ['sunibgram.access.v1', sign(id)]);
  let open = false;
  ws.onopen = () => (open = true);
  ws.onclose = () => {
    if (exec.scenario.progress >= 1) return; // the end of the test closes them too
    dropped.add(1);
    setTimeout(() => connect(id), 1000 * between(1, 5));
  };
  ws.onerror = () => check(open, { 'live connection opens': (v) => v });
}
