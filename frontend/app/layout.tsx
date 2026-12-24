import type { Metadata } from 'next';
import { DM_Sans } from 'next/font/google';
import './globals.css';
import { MainWrapper } from '@/components/layout/MainWrapper';
import { Providers } from '@/components/Providers';

const dmSans = DM_Sans({ subsets: ['latin'], variable: '--font-dm-sans', display: 'swap' });

export const metadata: Metadata = {
  title: { default: 'Sunibgram', template: '%s, Sunibgram' },
  description: 'Where BINUS students talk.',
};

// Runs before the first paint, so the page never flashes in the other theme. ThemeSync keeps it right after that.
const themeInitScript = `(function(){var t;try{t=localStorage.getItem('sunibgram-theme')}catch(e){}if(t!=='white'&&t!=='black')t=matchMedia('(prefers-color-scheme: dark)').matches?'black':'white';document.documentElement.dataset.theme=t})();`;

// Asks for the session while the page still loads its code. refreshClient.ts takes the answer.
const sessionScript = `if(!/^\\/(login|signup|forgot-password|about)(\\/|$)/.test(location.pathname))window.earlySession=fetch('/auth/refresh',{cache:'no-store'}).catch(function(){})`;

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return (
    <html lang="en" className={dmSans.variable} suppressHydrationWarning>
      <head>
        <script dangerouslySetInnerHTML={{ __html: themeInitScript }} />
        <script dangerouslySetInnerHTML={{ __html: sessionScript }} />
      </head>
      <body>
        <Providers>
          <MainWrapper>{children}</MainWrapper>
        </Providers>
      </body>
    </html>
  );
}
