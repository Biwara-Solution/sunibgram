'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useEffect, useRef, type ReactNode } from 'react';
import { ArrowLeft, Search } from '@/components/ui/icons';
import { Logo } from '@/components/ui/Logo';
import { PhoneMenu } from './PhoneMenu';

let firstPage = true;

interface PageProps {
  title: string;
  /** Shows a Back button. The path is used when there is no earlier page in the app. */
  back?: string;
  /** Sits at the right of the title. */
  extra?: ReactNode;
  /** Replaces the search button at the right of the phone bar. */
  phoneExtra?: ReactNode;
  children: ReactNode;
}

/** The title above the column on a computer, the top bar on a phone, and the column itself. */
export function Page({ title, back, extra, phoneExtra, children }: PageProps) {
  const router = useRouter();
  const titles = useRef<(HTMLHeadingElement | null)[]>([]);

  useEffect(() => {
    document.title = title === 'For you' ? 'Sunibgram' : `${title}, Sunibgram`;
  }, [title]);

  // After a page change the keyboard and the screen reader start at the title. Only one of the two is visible.
  useEffect(() => {
    if (!firstPage) titles.current.find((h) => h?.offsetParent)?.focus({ preventScroll: true });
    firstPage = false;
  }, []);

  const goBack = () => {
    if (window.history.length > 1) router.back();
    else router.push(back ?? '/');
  };
  const backButton = back && (
    <button type="button" className="icon-button" aria-label="Back" onClick={goBack}>
      <ArrowLeft size={22} />
    </button>
  );

  return (
    <>
      <header className="top-bar">
        {backButton || <PhoneMenu />}
        <h1 ref={(h) => void (titles.current[0] = h)} tabIndex={-1}>
          {title === 'For you' ? <Logo size={26} className="mx-auto" /> : title}
        </h1>
        {phoneExtra ?? (
          <Link href="/explore" aria-label="Search" className="icon-button">
            <Search size={22} />
          </Link>
        )}
      </header>
      <header className={`column-head${back ? ' has-back' : ''}`}>
        {backButton}
        <h1 ref={(h) => void (titles.current[1] = h)} tabIndex={-1}>
          {title}
        </h1>
        {extra && <div style={{ display: 'flex', marginLeft: 'auto' }}>{extra}</div>}
      </header>
      <div className="column">{children}</div>
    </>
  );
}
