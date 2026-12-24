import type { ReactNode } from 'react';
import { TextNav } from '@/components/about/TextNav';

export default function AboutTextLayout({ children }: { children: ReactNode }) {
  return (
    <div className="about-text">
      <TextNav />
      <main className="prose">{children}</main>
    </div>
  );
}
