'use client';

import { usePathname } from 'next/navigation';
import type { ReactNode } from 'react';
import { AuthGuard } from '@/components/auth/AuthGuard';
import { Composer } from '@/components/compose/Composer';
import { FindPeople } from '@/components/onboarding/FindPeople';
import { useLiveEvents } from '@/hooks/useLiveEvents';
import { useMyProfile } from '@/hooks/useMyProfile';
import { BottomBar } from './BottomBar';
import { RightPanel } from './RightPanel';
import { Sidebar } from './Sidebar';

const WITHOUT_FRAME = ['/login', '/signup', '/forgot-password', '/about'];
/** These pages need the space of the right column themselves. */
const WIDE = ['/bookmarks', '/settings', '/messages'];

const isUnder = (pathname: string, paths: string[]) =>
  paths.some((p) => pathname === p || pathname.startsWith(`${p}/`));

// Its own component, so a live event never draws the whole page again.
function LiveEvents() {
  useLiveEvents();
  return null;
}

/** A new account follows a few people before the app opens. */
function FirstTime({ children }: { children: ReactNode }) {
  const { data: profile } = useMyProfile();
  return profile?.onboarding_completed === false ? <FindPeople /> : children;
}

export function MainWrapper({ children }: { children: ReactNode }) {
  const pathname = usePathname();
  if (isUnder(pathname, WITHOUT_FRAME)) return <>{children}</>;
  // The admin brings its own frame.
  if (isUnder(pathname, ['/admin'])) return <AuthGuard>{children}</AuthGuard>;

  const wide = isUnder(pathname, WIDE);
  const columns = pathname === '/columns';
  return (
    <AuthGuard>
      <LiveEvents />
      <FirstTime>
        <Composer />
        <a href="#main" className="skip-link">
          Skip to content
        </a>
        <div className={`shell${columns ? ' is-columns' : ''}`}>
          <Sidebar />
          <div className="shell-main">
            <main id="main" className={`app-main${wide ? ' is-wide' : ''}`}>
              {children}
            </main>
            {!wide && !columns && <RightPanel />}
          </div>
        </div>
        <BottomBar />
      </FirstTime>
    </AuthGuard>
  );
}
