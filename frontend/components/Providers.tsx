'use client';

import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { usePathname } from 'next/navigation';
import { useState, type CSSProperties } from 'react';
import { Toaster } from 'sonner';
import { ThemeSync } from '@/components/ThemeSync';
import { ApiError } from '@/lib/api';

/** The colours of the page, the other way round. */
const TOAST_LOOK = {
  '--normal-bg': 'var(--text)',
  '--normal-text': 'var(--bg)',
  '--normal-border': 'var(--text)',
  '--border-radius': '12px',
  fontFamily: 'inherit',
} as CSSProperties;

/** In the admin a message is one more box at the bottom right. */
const ADMIN_TOAST_LOOK = {
  ...TOAST_LOOK,
  '--normal-bg': 'var(--raise)',
  '--normal-text': 'var(--text)',
  '--normal-border': 'var(--line)',
  '--border-radius': '6px',
} as CSSProperties;

function Toasts() {
  const isAdmin = usePathname().startsWith('/admin');
  return (
    <Toaster
      position={isAdmin ? 'bottom-right' : 'bottom-center'}
      duration={isAdmin ? 5000 : undefined}
      // Above the bar with the pages.
      mobileOffset={isAdmin ? undefined : { bottom: 'calc(72px + env(safe-area-inset-bottom))' }}
      style={isAdmin ? ADMIN_TOAST_LOOK : TOAST_LOOK}
    />
  );
}

export function Providers({ children }: { children: React.ReactNode }) {
  const [queryClient] = useState(
    () =>
      new QueryClient({
        defaultOptions: {
          queries: {
            // Asking again does not change a "not found" or a "not allowed".
            retry: (failures, error) => failures < 2 && !(error instanceof ApiError && error.status >= 400 && error.status < 500),
          },
          // Without internet a save fails at once and says so. The default waits in silence.
          mutations: { networkMode: 'always' },
        },
      }),
  );
  return (
    <QueryClientProvider client={queryClient}>
      <ThemeSync />
      {children}
      <Toasts />
    </QueryClientProvider>
  );
}
