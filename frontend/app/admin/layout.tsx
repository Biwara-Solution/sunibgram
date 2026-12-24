import { Suspense, type ReactNode } from 'react';
import { Frame } from '@/components/admin/Frame';
import './admin.css';

export default function AdminLayout({ children }: { children: ReactNode }) {
  return (
    <Frame>
      {/* The lists read their search from the address. */}
      <Suspense>{children}</Suspense>
    </Frame>
  );
}
