'use client';

import dynamic from 'next/dynamic';
import { usePathname } from 'next/navigation';
import { useEffect, type ReactNode } from 'react';

// A file of its own, so the public pages do not load it.
const SignedInFrame = dynamic(() => import('./SignedInFrame').then((m) => m.SignedInFrame));

const WITHOUT_FRAME = ['/login', '/signup', '/forgot-password', '/about'];

export function MainWrapper({ children }: { children: ReactNode }) {
  const pathname = usePathname();
  // The new page is here: see instrumentation-client.ts.
  useEffect(() => document.documentElement.removeAttribute('data-going'), [pathname]);
  if (WITHOUT_FRAME.some((p) => pathname === p || pathname.startsWith(`${p}/`))) return <>{children}</>;
  return <SignedInFrame pathname={pathname}>{children}</SignedInFrame>;
}
