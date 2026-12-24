import { cookies } from 'next/headers';
import { NextResponse, type NextRequest } from 'next/server';
import { refuseForeign } from '@/lib/auth/ownRequest';

const SID_COOKIE_OPTIONS = {
  httpOnly: true,
  secure: process.env.NODE_ENV === 'production',
  sameSite: 'lax' as const,
  path: '/',
  maxAge: 60 * 60 * 24 * 7,
};

interface SetSessionBody {
  sid?: unknown;
}

export async function POST(request: NextRequest) {
  const refused = refuseForeign(request);
  if (refused) return refused;

  const body = (await request.json().catch(() => null)) as SetSessionBody | null;

  if (typeof body?.sid !== 'string' || body.sid.length === 0) {
    return NextResponse.json({ message: 'Missing sid' }, { status: 400 });
  }

  const cookieStore = await cookies();
  cookieStore.set('sid', body.sid, SID_COOKIE_OPTIONS);

  return NextResponse.json({ ok: true });
}
