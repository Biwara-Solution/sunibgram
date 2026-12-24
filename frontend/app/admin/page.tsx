'use client';

import Link from 'next/link';
import { useState } from 'react';
import { toast } from 'sonner';
import { Failed, Head } from '@/components/admin/parts';
import { Ask } from '@/components/ui/Modal';
import { useAdminAction, useAdminQuery } from '@/hooks/useAdmin';
import { errorText } from '@/lib/errorText';
import { clearCopies, getOverview, type Overview } from '@/lib/services/admin';

const WAITING: { key: keyof Overview; title: string; text: string; href: string; button: string }[] = [
  {
    key: 'open_reports',
    title: 'Reports to check',
    text: 'Posts and people that students reported',
    href: '/admin/reports?filter=pending',
    button: 'Check reports',
  },
  {
    key: 'pending_events',
    title: 'Events to review',
    text: 'Hidden from students until you decide',
    href: '/admin/events?filter=pending',
    button: 'Review events',
  },
  { key: 'open_feedback', title: 'Feedback to read', text: 'Bugs and requests', href: '/admin/feedback?filter=open', button: 'Read feedback' },
];

const IN_THE_APP: { key: keyof Overview; title: string; text: string }[] = [
  { key: 'accounts', title: 'Accounts', text: 'Verified @binus.ac.id addresses' },
  { key: 'communities', title: 'Communities', text: 'Public and private' },
  { key: 'upcoming_events', title: 'Events coming up', text: 'Approved, not over yet' },
];

export default function AdminOverviewPage() {
  const { data, error, isError, refetch } = useAdminQuery(['overview'], getOverview);
  const [asking, setAsking] = useState(false);
  const clear = useAdminAction((_: void, token) => clearCopies(token), { quiet: true });
  const number = (key: keyof Overview) =>
    data ? data[key].toLocaleString('en') : <span className="bone" style={{ width: 40, height: 20 }} aria-label="Loading" role="img" />;

  return (
    <>
      <Head title="Overview" />
      {isError && !data ? (
        <div className="adm-frame">
          <Failed title="Couldn't load the numbers" error={error} retry={() => void refetch()} />
        </div>
      ) : (
        <>
          <section className="adm-section">
            <h2>
              Waiting for you <small>Oldest first</small>
            </h2>
            <ul className="adm-frame">
              {WAITING.map(({ key, title, text, href, button }) => (
                <li key={key} className="adm-waiting">
                  <b className="adm-number">{number(key)}</b>
                  <div>
                    <h3>{title}</h3>
                    <p>{text}</p>
                  </div>
                  <Link href={href} className="button">
                    {button}
                  </Link>
                </li>
              ))}
            </ul>
          </section>
          <section className="adm-section">
            <h2>In the app</h2>
            <ul className="adm-numbers">
              {IN_THE_APP.map(({ key, title, text }) => (
                <li key={key} className="adm-frame">
                  <h3>{title}</h3>
                  <b className="adm-number">{number(key)}</b>
                  <p>{text}</p>
                </li>
              ))}
            </ul>
          </section>
        </>
      )}
      <section className="adm-section">
        <h2>Upkeep</h2>
        <div className="adm-frame adm-waiting">
          <div>
            <h3>Clear saved copies</h3>
            <p>Use it when a page still shows old data. The app is slower for a minute after.</p>
          </div>
          <button type="button" className="button" onClick={() => setAsking(true)}>
            Clear copies
          </button>
        </div>
      </section>
      {asking && (
        <Ask
          title="Clear all saved copies?"
          text="The app is slower for about a minute."
          ok="Clear copies"
          busy={clear.isPending}
          error={clear.isError ? errorText(clear.error, "Couldn't clear them. Try again.") : undefined}
          onOk={() =>
            clear.mutate(undefined, {
              onSuccess: () => {
                setAsking(false);
                toast('Copies cleared');
              },
            })
          }
          onClose={() => {
            setAsking(false);
            clear.reset();
          }}
        />
      )}
    </>
  );
}
