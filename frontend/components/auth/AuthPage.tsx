'use client';

import Link from 'next/link';
import { useEffect, useRef, type ReactNode } from 'react';
import { Logo } from '@/components/ui/Logo';

interface AuthPageProps {
  title: string;
  text: ReactNode;
  /** Sits at the end of the top bar: how far someone is. */
  step?: string;
  children: ReactNode;
}

/** The frame around everything before the app itself: logging in, joining, the first people to follow. */
export function AuthPage({ title, text, step, children }: AuthPageProps) {
  const heading = useRef<HTMLHeadingElement>(null);
  const shown = useRef(title);

  // The next step begins at its title, unless a field already has the cursor.
  useEffect(() => {
    if (shown.current === title) return;
    shown.current = title;
    window.scrollTo(0, 0);
    if (document.activeElement === document.body) heading.current?.focus();
  }, [title]);

  return (
    <div className="auth-page">
      <header>
        <Link href="/about">
          <Logo size={28} />
          <span aria-hidden="true">Sunibgram</span>
        </Link>
        {step && <span>{step}</span>}
      </header>
      <main>
        <h1 ref={heading} tabIndex={-1}>
          {title}
        </h1>
        <p>{text}</p>
        {children}
      </main>
    </div>
  );
}
