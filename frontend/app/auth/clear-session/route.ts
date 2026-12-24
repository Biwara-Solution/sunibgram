import { cookies } from 'next/headers';
import { NextResponse, type NextRequest } from 'next/server';
import { refuseForeign } from '@/lib/auth/ownRequest';

export async function POST(request: NextRequest) {
  const refused = refuseForeign(request);
  if (refused) return refused;

  const cookieStore = await cookies();
  cookieStore.delete('sid');

  return NextResponse.json({ ok: true });
}
