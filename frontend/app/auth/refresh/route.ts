import { cookies } from 'next/headers';
import { NextResponse } from 'next/server';

const SID_COOKIE_OPTIONS = {
  httpOnly: true,
  secure: process.env.NODE_ENV === 'production',
  sameSite: 'lax' as const,
  path: '/',
  maxAge: 60 * 60 * 24 * 7,
};

interface RefreshResponse {
  access_token: string;
  sid: string;
}

function isRefreshResponse(value: unknown): value is RefreshResponse {
  if (typeof value !== 'object' || value === null) return false;

  const response = value as Record<string, unknown>;
  return (
    typeof response.access_token === 'string' &&
    typeof response.sid === 'string'
  );
}

export async function GET() {
  const cookieStore = await cookies();
  const sid = cookieStore.get('sid')?.value;

  if (!sid) {
    return NextResponse.json({ authenticated: false, revoked: true });
  }

  const baseUrl = (process.env.API_URL ?? process.env.NEXT_PUBLIC_API_URL ?? '').replace(/\/+$/, '');
  if (!baseUrl) {
    console.error('[/auth/refresh] API_URL is missing');
    return NextResponse.json({ message: 'Server misconfiguration', transient: true }, { status: 500 });
  }

  let response: Response;
  try {
    response = await fetch(`${baseUrl}/api/auth/refresh`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ sid }),
    });
  } catch (err) {
    console.error('[/auth/refresh] network', err);
    return NextResponse.json({ authenticated: false, transient: true }, { status: 503 });
  }

  if (response.status === 401 || response.status === 403) {
    cookieStore.delete('sid');
    return NextResponse.json({ authenticated: false, revoked: true });
  }

  if (response.status === 429) {
    const retryAfter = response.headers.get('retry-after') ?? '1';
    return NextResponse.json(
      { authenticated: false, transient: true, retry_after: Number(retryAfter) || 1 },
      { status: 429, headers: { 'Retry-After': retryAfter } }
    );
  }

  if (!response.ok) {
    console.error('[/auth/refresh] the server answered', response.status);
    return NextResponse.json({ authenticated: false, transient: true }, { status: 503 });
  }

  let data: unknown;
  try {
    data = await response.json();
  } catch (err) {
    console.error('[/auth/refresh] not JSON', err);
    return NextResponse.json({ authenticated: false, transient: true }, { status: 503 });
  }

  if (!isRefreshResponse(data)) {
    console.error('[/auth/refresh] an answer without a session');
    return NextResponse.json({ authenticated: false, transient: true }, { status: 503 });
  }

  // Always set again, so the 7 days count from the last visit, as on the server.
  cookieStore.set('sid', data.sid, SID_COOKIE_OPTIONS);

  return NextResponse.json({
    authenticated: true,
    access_token: data.access_token,
  });
}
