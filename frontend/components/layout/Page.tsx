'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useEffect, useLayoutEffect, useRef, type ReactNode } from 'react';
import { ArrowLeft, Search } from '@/components/ui/icons';
import { Logo } from '@/components/ui/Logo';
import { useOnline } from '@/hooks/useOnline';
import { saveListPlaces } from '@/lib/listPlaces';
import { PhoneMenu } from './PhoneMenu';

let firstPage = true;

interface PageProps {
  title: string;
  /** The title of the browser tab, when it has to say more. */
  tabTitle?: string;
  /** Shows a Back button. The path is used when there is no earlier page in the app. */
  back?: string;
  /** Sits directly after the title, and in a row of its own on a phone. */
  beside?: ReactNode;
  /** Sits at the right of the title. */
  extra?: ReactNode;
  /** Replaces the search button at the right of the phone bar. */
  phoneExtra?: ReactNode;
  /** The list beside a page. That page names the window and has the h1. In a small window the list is a page of its own. */
  isList?: boolean;
  children: ReactNode;
}

/** The title above the column on a computer, the top bar on a phone, and the column itself. */
export function Page({ title, tabTitle = title, back, beside, extra, phoneExtra, isList, children }: PageProps) {
  const router = useRouter();
  const online = useOnline();
  const titles = useRef<(HTMLHeadingElement | null)[]>([]);

  useEffect(() => {
    if (isList) return;
    document.title = title === 'For you' ? 'Sunibgram' : `${tabTitle}, Sunibgram`;
  }, [title, tabTitle, isList]);

  useLayoutEffect(() => saveListPlaces, []);

  // After a page change the keyboard and the screen reader start at the title. Only one of the two is visible.
  useEffect(() => {
    if (isList) return;
    if (!firstPage) titles.current.find((h) => h?.offsetParent)?.focus({ preventScroll: true });
    firstPage = false;
  }, [isList]);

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
      {beside && <div className="phone-beside">{beside}</div>}
      <header className={`column-head${back ? ' has-back' : ''}`}>
        {backButton}
        <h1 ref={(h) => void (titles.current[1] = h)} tabIndex={-1}>
          {title}
        </h1>
        {isList && <h2>{title}</h2>}
        {beside}
        {extra && <div style={{ display: 'flex', marginLeft: 'auto' }}>{extra}</div>}
      </header>
      <div className="column">
        {!online && !isList && (
          <p role="status" className="offline-note">
            You are offline. The rest loads when the connection is back.
          </p>
        )}
        {children}
      </div>
    </>
  );
}

interface TwoPaneProps {
  /** On a phone and a small window only one of the two shows. */
  show: 'list' | 'page';
  title: string;
  extra?: ReactNode;
  list: ReactNode;
  children: ReactNode;
}

/** A list of places on the left, the chosen one on the right. The children bring their own Page. */
export function TwoPane({ show, title, extra, list, children }: TwoPaneProps) {
  return (
    <div className="two-pane" data-show={show}>
      <section aria-label={title}>
        <Page title={title} extra={extra} phoneExtra={extra} isList>
          {list}
        </Page>
      </section>
      <div>{children}</div>
    </div>
  );
}

interface PaneLinkProps {
  href: string;
  current: boolean;
  icon: ReactNode;
  title: string;
  text?: string;
}

export function PaneLink({ href, current, icon, title, text }: PaneLinkProps) {
  return (
    <Link href={href} className="pane-link" aria-current={current ? 'page' : undefined}>
      <span>{icon}</span>
      <span>
        <b className="truncate">{title}</b>
        {text}
      </span>
    </Link>
  );
}
