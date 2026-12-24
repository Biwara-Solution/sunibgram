export interface RefreshOk {
  status: "ok";
  accessToken: string;
}

export interface RefreshRevoked {
  status: "revoked";
}

export interface RefreshTransient {
  status: "transient";
  retryAfterMs?: number;
}

export type RefreshResult = RefreshOk | RefreshRevoked | RefreshTransient;

interface RefreshPayload {
  authenticated?: boolean;
  access_token?: string;
  revoked?: boolean;
  transient?: boolean;
  retry_after?: number;
}

function isRefreshPayload(value: unknown): value is RefreshPayload {
  return typeof value === "object" && value !== null;
}

let inflight: Promise<RefreshResult> | null = null;

declare global {
  interface Window {
    /** Asked by the script in app/layout.tsx, before this code was here. Empty when that failed. */
    earlySession?: Promise<Response | undefined>;
  }
}

async function doRefresh(): Promise<RefreshResult> {
  const early = window.earlySession;
  window.earlySession = undefined;
  let response: Response;
  try {
    response = (await early) ?? (await fetch("/auth/refresh", { cache: "no-store" }));
  } catch {
    return { status: "transient" };
  }

  let data: unknown = null;
  try {
    data = await response.json();
  } catch {
    return { status: "transient" };
  }

  if (!isRefreshPayload(data)) {
    return { status: "transient" };
  }

  if (data.authenticated && typeof data.access_token === "string") {
    return { status: "ok", accessToken: data.access_token };
  }

  if (data.revoked === true) {
    return { status: "revoked" };
  }

  if (response.status === 429) {
    const retryAfterSec =
      typeof data.retry_after === "number"
        ? data.retry_after
        : Number(response.headers.get("retry-after") ?? "1") || 1;
    return {
      status: "transient",
      retryAfterMs: Math.max(100, retryAfterSec * 1000),
    };
  }

  if (data.transient === true || response.status >= 500) {
    return { status: "transient" };
  }

  if (response.status === 401 || response.status === 403) {
    return { status: "revoked" };
  }

  return { status: "transient" };
}

export function refreshOnce(): Promise<RefreshResult> {
  if (inflight) return inflight;
  inflight = doRefresh().finally(() => {
    inflight = null;
  });
  return inflight;
}
