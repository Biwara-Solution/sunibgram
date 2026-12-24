import { renewSession } from '@/lib/auth/session';
import { useAuthStore } from '@/stores/authStore';

export class ApiError extends Error {
  /** 0 means the server was not reached. */
  readonly status: number;
  readonly body?: unknown;

  constructor(message: string, status: number, body?: unknown) {
    super(message);
    this.status = status;
    this.body = body;
    this.name = 'ApiError';
  }
}

async function send(url: string, options: RequestInit, token?: string): Promise<Response> {
  const headers = new Headers(options.headers);
  if (token) headers.set('Authorization', `Bearer ${token}`);
  if (options.body !== undefined && !(options.body instanceof FormData)) {
    headers.set('Content-Type', 'application/json');
  }
  try {
    // Without a limit a lost connection keeps a message "sending", and the next ones wait behind it.
    const signal = AbortSignal.timeout(options.body instanceof FormData ? 5 * 60_000 : 30_000);
    return await fetch(url, { signal, ...options, headers });
  } catch (err) {
    if (err instanceof DOMException && err.name === 'AbortError') throw err;
    throw new ApiError("Couldn't connect. Check your internet.", 0);
  }
}

async function request<T>(
  path: string,
  options: RequestInit & { token?: string } = {}
): Promise<T> {
  const { token, ...fetchOptions } = options;
  if (token !== undefined && !token) {
    throw new ApiError('Log in to continue.', 401);
  }
  const baseUrl = (process.env.NEXT_PUBLIC_API_URL ?? '').replace(/\/+$/, '');
  const url = `${baseUrl}${path.startsWith('/') ? path : `/${path}`}`;

  // A component may still hold the token from before the last renewal.
  const current = token && (useAuthStore.getState().token ?? token);
  let res = await send(url, fetchOptions, current);

  if (res.status === 401 && current) {
    const latest = useAuthStore.getState().token;
    if (latest && latest !== current) {
      res = await send(url, fetchOptions, latest);
    } else {
      const renewed = await renewSession();
      if (renewed.status === 'ok') {
        res = await send(url, fetchOptions, renewed.accessToken);
      } else if (renewed.status === 'transient') {
        throw new ApiError("Couldn't connect. Check your internet.", 0);
      }
    }
  }

  if (!res.ok) {
    const error = (await res.json().catch(() => null)) as { message?: string } | null;
    throw new ApiError(error?.message ?? 'Request failed', res.status, error);
  }

  if (res.status === 204) {
    return undefined as T;
  }

  return res.json() as Promise<T>;
}

export const api = {
  get: <T>(path: string, token?: string) =>
    request<T>(path, { method: 'GET', token }),

  // The server answers a second request with the same key like the first, and does nothing again.
  post: <T>(path: string, body?: unknown, token?: string, keepalive?: boolean, key?: string) =>
    request<T>(path, {
      method: 'POST',
      keepalive,
      headers: key ? { 'Idempotency-Key': key } : undefined,
      body: body instanceof FormData ? body : JSON.stringify(body),
      token,
    }),

  put: <T>(path: string, body?: unknown, token?: string) =>
    request<T>(path, {
      method: 'PUT',
      body: body instanceof FormData ? body : JSON.stringify(body),
      token,
    }),

  patch: <T>(path: string, body?: unknown, token?: string) =>
    request<T>(path, {
      method: 'PATCH',
      body: body instanceof FormData ? body : JSON.stringify(body),
      token,
    }),

  delete: <T>(path: string, token?: string, body?: unknown) =>
    request<T>(path, { method: 'DELETE', body: JSON.stringify(body), token }),
};
