'use client';

import { DM_Sans } from 'next/font/google';
import { useEffect } from 'react';
import './globals.css';
import { Empty } from '@/components/ui/Empty';
import { AlertTriangle } from '@/components/ui/icons';
import { reportCrash } from '@/lib/reportCrash';

const dmSans = DM_Sans({ subsets: ['latin'], variable: '--font-dm-sans', display: 'swap' });

// The root layout is gone here, so the theme it sets is read again.
function theme() {
  try {
    const chosen = localStorage.getItem('sunibgram-theme');
    if (chosen === 'white' || chosen === 'black') return chosen;
  } catch {
    // Storage is turned off: follow the device.
  }
  return typeof matchMedia === 'function' && !matchMedia('(prefers-color-scheme: dark)').matches ? 'white' : 'black';
}

/** Used when the frame itself could not be drawn. */
export default function GlobalError({ error, unstable_retry }: { error: Error; unstable_retry: () => void }) {
  useEffect(() => reportCrash(error), [error]);
  return (
    <html lang="en" className={dmSans.variable} data-theme={theme()} suppressHydrationWarning>
      <body>
        <title>Sunibgram</title>
        <main role="alert">
          <Empty title="Couldn't show this page" icon={<AlertTriangle size={26} />}>
            <button type="button" className="button is-solid" onClick={() => unstable_retry()}>
              Try again
            </button>
          </Empty>
        </main>
      </body>
    </html>
  );
}
