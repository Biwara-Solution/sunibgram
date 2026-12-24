'use client';

import dynamic from 'next/dynamic';
import { useEffect, type ReactNode } from 'react';
import { AuthGuard } from '@/components/auth/AuthGuard';
import { useLiveEvents } from '@/hooks/useLiveEvents';
import { useMyProfile } from '@/hooks/useMyProfile';
import { useComposeStore } from '@/stores/composeStore';
import { BottomBar } from './BottomBar';
import { RightPanel } from './RightPanel';
import { Sidebar } from './Sidebar';

const loadComposer = () => import('@/components/compose/Composer');
const Composer = dynamic(() => loadComposer().then((m) => m.Composer), { ssr: false });
const FindPeople = dynamic(() => import('@/components/onboarding/FindPeople').then((m) => m.FindPeople), { ssr: false });

/** These pages need the space of the right column themselves. */
const WIDE = ['/bookmarks', '/settings', '/messages'];

// Its own component, so a live event never draws the whole page again.
function LiveEvents() {
  useLiveEvents();
  return null;
}

/** The window for a new post. Its code comes after the page, so it is there before the first tap. */
function LateComposer() {
  const isOpen = useComposeStore((s) => !!s.target);
  useEffect(() => void loadComposer().catch(() => {}), []);
  return isOpen ? <Composer /> : null;
}

/** A new account follows a few people before the app opens. */
function FirstTime({ children }: { children: ReactNode }) {
  const { data: profile } = useMyProfile();
  return profile?.onboarding_completed === false ? <FindPeople /> : children;
}

/** Everything around the pages of someone who is logged in. */
export function SignedInFrame({ pathname, children }: { pathname: string; children: ReactNode }) {
  // The admin brings its own frame.
  if (pathname === '/admin' || pathname.startsWith('/admin/')) return <AuthGuard>{children}</AuthGuard>;

  const wide = WIDE.some((p) => pathname === p || pathname.startsWith(`${p}/`));
  const columns = pathname === '/columns';
  return (
    <AuthGuard>
      <LiveEvents />
      <FirstTime>
        <LateComposer />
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
