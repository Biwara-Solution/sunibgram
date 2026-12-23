'use client';

import { usePathname } from 'next/navigation';
import { useState, type ReactNode } from 'react';
import { AuthGuard } from '@/components/auth/AuthGuard';
import { Composer } from '@/components/compose/Composer';
import { AboutIntroModal } from '@/components/onboarding/AboutIntroModal';
import { OnboardingModal } from '@/components/onboarding/OnboardingModal';
import { useCompleteOnboarding } from '@/hooks/useCompleteOnboarding';
import { useLiveEvents } from '@/hooks/useLiveEvents';
import { useMyProfile } from '@/hooks/useMyProfile';
import { BottomBar } from './BottomBar';
import { RightPanel } from './RightPanel';
import { Sidebar } from './Sidebar';

const WITHOUT_FRAME = ['/login', '/signup', '/forgot-password', '/about'];
/** These pages need the space of the right column themselves. */
const WIDE = ['/bookmarks', '/settings', '/messages', '/admin'];

const isUnder = (pathname: string, paths: string[]) =>
  paths.some((p) => pathname === p || pathname.startsWith(`${p}/`));

// Its own component, so a live event never draws the whole page again.
function LiveEvents() {
  useLiveEvents();
  return null;
}

/** For a new account: follow a few people, then a short introduction. Closing that ends it for good. */
function OnboardingGate() {
  const { data: profile } = useMyProfile();
  const complete = useCompleteOnboarding();
  const [followed, setFollowed] = useState(false);

  if (profile?.onboarding_completed !== false) return null;
  if (!followed) return <OnboardingModal open onFollowStepDone={() => setFollowed(true)} />;
  return <AboutIntroModal open onClose={() => complete.mutate()} />;
}

export function MainWrapper({ children }: { children: ReactNode }) {
  const pathname = usePathname();
  if (isUnder(pathname, WITHOUT_FRAME)) return <>{children}</>;

  const wide = isUnder(pathname, WIDE);
  return (
    <AuthGuard>
      <LiveEvents />
      <OnboardingGate />
      <Composer />
      <a href="#main" className="skip-link">
        Skip to content
      </a>
      <div className="shell">
        <Sidebar />
        <div className="shell-main">
          <main id="main" className={`app-main${wide ? ' is-wide' : ''}`}>
            {children}
          </main>
          {!wide && <RightPanel />}
        </div>
      </div>
      <BottomBar />
    </AuthGuard>
  );
}
