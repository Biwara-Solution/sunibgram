'use client';

import Link from 'next/link';
import { Logo } from '@/components/ui/Logo';
import { useAuthStore } from '@/stores/authStore';

/** Joining, or the way back for someone who already did. */
export function JoinButton() {
  const isMember = useAuthStore((s) => s.user !== null);
  return (
    <Link href={isMember ? '/' : '/signup'} className="button is-solid">
      {isMember ? 'Open my feed' : 'Create account'}
    </Link>
  );
}

export function JoinBox() {
  const isMember = useAuthStore((s) => s.user !== null);
  if (isMember) return null;
  return (
    <section className="about-end">
      <h2>You already have the email. The rest takes three short forms.</h2>
      <JoinButton />
    </section>
  );
}

export function AboutHeader() {
  const isMember = useAuthStore((s) => s.user !== null);
  return (
    <header className="about-header">
      <Link href="/about" className="about-logo">
        <Logo size={28} />
        <span aria-hidden="true">Sunibgram</span>
      </Link>
      <nav aria-label="About">
        <Link href="/about#what">What it does</Link>
        <Link href="/about/algorithm">How the feed works</Link>
        <Link href="/about/help">Help</Link>
      </nav>
      <div className={isMember ? undefined : 'has-login'}>
        {!isMember && (
          <Link href="/login" className="button">
            Log in
          </Link>
        )}
        <JoinButton />
      </div>
    </header>
  );
}
