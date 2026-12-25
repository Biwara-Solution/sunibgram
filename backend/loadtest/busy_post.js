// One post that 2,000 students read, like and answer at the same time. See README.md for how to run it.
import http from 'k6/http';
import crypto from 'k6/crypto';
import encoding from 'k6/encoding';
import exec from 'k6/execution';
import { sleep } from 'k6';
import { Rate } from 'k6/metrics';

const HOSTS = (__ENV.HOST || '127.0.0.1:8090').split(',');
const POST = __ENV.POST;
// The part of the rounds, about 5 seconds each, in which a student likes the post or takes the like back.
const LIKE = Number(__ENV.LIKE || 0.15);

export const options = {
  scenarios: { students: { executor: 'ramping-vus', stages: [{ duration: '5s', target: 2000 }, { duration: '35s', target: 2000 }], gracefulStop: '5s' } },
  summaryTrendStats: ['med', 'p(95)', 'p(99)', 'max', 'count'],
  thresholds: {
    'http_req_duration{kind:read}': ['p(95)<500'],
    'http_req_duration{kind:write}': ['p(95)<800'],
    refused: ['rate<0.01'],
  },
};

const refused = new Rate('refused');
const b64 = (v) => encoding.b64encode(v, 'rawurl');
let token;
let liked = false;

function sign(id) {
  const now = Math.floor(Date.now() / 1000);
  const head = b64(JSON.stringify({ alg: 'HS256', typ: 'JWT' }));
  const body = b64(JSON.stringify({ user_id: id, username: `student_${id - 1000}`, email: `student${id - 1000}@binus.ac.id`, role_id: 1, role_name: 'user', sid: `load-${id}`, iss: 'sunibgram-api', iat: now, exp: now + 3600 }));
  return `${head}.${body}.${crypto.hmac('sha256', __ENV.JWT_SECRET, `${head}.${body}`, 'base64rawurl')}`;
}

export default function () {
  const id = 1000 + exec.vu.idInTest;
  token = token || sign(id);
  const call = (method, path, kind, body, headers) => {
    const res = http.request(method, `http://${HOSTS[id % HOSTS.length]}/api/threads${path}`, body, {
      headers: { Authorization: `Bearer ${token}`, 'X-Forwarded-For': `10.1.${(id >> 8) & 255}.${id & 255}`, ...headers },
      tags: { kind, name: `${method} ${kind}` },
    });
    refused.add(res.status === 0 || res.status >= 500 || res.status === 429, { status: String(res.status) });
  };
  call('GET', `/${POST}`, 'read');
  call('GET', `/${POST}/chain?sort=top&limit=20`, 'read');
  if (Math.random() < LIKE) {
    liked = !liked;
    call(liked ? 'POST' : 'DELETE', `/${POST}/${liked ? 'like' : 'unlike'}`, 'write');
  }
  if (Math.random() < LIKE / 10) {
    const field = (name, value) => `--load\r\nContent-Disposition: form-data; name="${name}"\r\n\r\n${value}\r\n`;
    call('POST', '', 'write', `${field('content', `Load reply ${id}-${Math.random()}`)}${field('parent_id', POST)}--load--\r\n`, {
      'Content-Type': 'multipart/form-data; boundary=load',
      'Idempotency-Key': `${id}-${Math.random()}`,
    });
  }
  sleep(2.5 + Math.random() * 5);
}
