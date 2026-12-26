export type RefreshResult =
  | { status: 'ok'; accessToken: string }
  /** Nobody is signed in any more. */
  | { status: 'revoked' }
  /** The server did not answer well. Try again later, and sign nobody out. */
  | { status: 'transient'; retryAfterMs?: number };

/** Every request waits for this one, so it may not wait for good. app.html has the same number. */
const LONGEST_MS = 15_000;

let inflight: Promise<RefreshResult> | null = null;

async function refresh(): Promise<RefreshResult> {
  const early = window.earlySession;
  window.earlySession = undefined;
  try {
    const response = (await early) ?? (await fetch('/api/auth/refresh', { method: 'POST', cache: 'no-store', signal: AbortSignal.timeout(LONGEST_MS) }));
    if (response.status === 429) {
      const seconds = Number(response.headers.get('retry-after') ?? '1') || 1;
      return { status: 'transient', retryAfterMs: seconds * 1000 };
    }
    if (!response.ok) return { status: 'transient' };
    const { access_token } = (await response.json()) as { access_token?: string | null };
    if (access_token === undefined) return { status: 'transient' };
    return access_token ? { status: 'ok', accessToken: access_token } : { status: 'revoked' };
  } catch {
    return { status: 'transient' };
  }
}

/** Two callers at the same time share one request. */
export function refreshOnce(): Promise<RefreshResult> {
  inflight ??= refresh().finally(() => (inflight = null));
  return inflight;
}
