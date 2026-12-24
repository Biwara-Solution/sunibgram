import type { ReactNode } from 'react';
import { AlertTriangle } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { parseTime } from '@/lib/utils';

export const exact = (n: number) => n.toLocaleString('en-GB');

export const since = (date: string) =>
  `Counted since ${parseTime(date).toLocaleDateString('en-GB', { day: 'numeric', month: 'long' })}`;

export function NumberList({ children }: { children: ReactNode }) {
  return <dl className="insight-list">{children}</dl>;
}

export function NumberRow({ label, text, value }: { label: string; text?: string; value: number }) {
  return (
    <div>
      <dt>
        {label}
        {text && <span>{text}</span>}
      </dt>
      <dd>{exact(value)}</dd>
    </div>
  );
}

export function InsightsLoading() {
  return (
    <div role="status" aria-label="Loading insights">
      <div className="insight-views">
        <span className="bone" style={{ width: '34%', height: 12 }} />
        <span className="bone" style={{ width: '46%', height: 34, marginTop: 14 }} />
      </div>
      {[0, 1, 2, 3].map((i) => (
        <div key={i} className="insight-bones">
          <span className="bone" />
          <span className="bone" />
        </div>
      ))}
    </div>
  );
}

export function InsightsFailed({ onRetry }: { onRetry: () => void }) {
  return (
    <Empty icon={<AlertTriangle size={26} />} title="Couldn't load insights" text="Check your connection.">
      <button type="button" className="button is-solid" onClick={onRetry}>
        Try again
      </button>
    </Empty>
  );
}
