import Link from 'next/link';
import type { ReactNode } from 'react';
import { AboutHeader } from '@/components/about/AboutHeader';

export default function AboutLayout({ children }: { children: ReactNode }) {
  return (
    <div className="about">
      <AboutHeader />
      {children}
      <footer className="about-footer">
        <div>
          <Link href="/about/algorithm">How the feed works</Link>
          <Link href="/about/help">Help</Link>
          <Link href="/about/story">Our story</Link>
          <Link href="/about/news">News</Link>
          <Link href="/about/privacy">Privacy</Link>
          <Link href="/about/terms">Terms</Link>
          <p>Built by students. Not an official BINUS product.</p>
        </div>
      </footer>
    </div>
  );
}
