import { NextResponse, type NextRequest } from 'next/server';

/** Refuses a request to change the session that does not come from a page of this site. */
export function refuseForeign(request: NextRequest): NextResponse | undefined {
  const { headers } = request;
  const first = (name: string) => headers.get(name)?.split(',')[0].trim();
  let origin: URL | undefined;
  try {
    origin = new URL(headers.get('origin') ?? '');
  } catch {
    // No Origin, or "null": refused below.
  }
  const isOwn =
    !!origin &&
    (origin.host === headers.get('host') || origin.host === first('x-forwarded-host')) &&
    (first('x-forwarded-proto') !== 'https' || origin.protocol === 'https:');
  if (isOwn && headers.get('content-type')?.startsWith('application/json')) return undefined;
  return NextResponse.json({ message: 'Forbidden' }, { status: 403 });
}
