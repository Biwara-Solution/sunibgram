'use client';

import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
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
      <Toaster position="bottom-center" style={TOAST_LOOK} />
    </QueryClientProvider>
  );
}
