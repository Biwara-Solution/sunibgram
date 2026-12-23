'use client';

interface StatusBadgeProps {
  status: string;
}

const COLORS: Record<string, { bg: string; fg: string }> = {
  approved:    { bg: 'var(--ok-soft)',  fg: 'var(--ok)' },
  pending:     { bg: 'var(--warn-soft)',  fg: 'var(--warn)' },
  declined:    { bg: 'var(--danger-soft)',  fg: 'var(--danger)' },
  revision:    { bg: 'var(--hover)', fg: 'var(--link)' },
  resolved:    { bg: 'var(--ok-soft)',  fg: 'var(--ok)' },
  in_progress: { bg: 'var(--hover)', fg: 'var(--link)' },
  dismissed:   { bg: 'var(--raise)',   fg: 'var(--sec)' },
  open:        { bg: 'var(--danger-soft)',  fg: 'var(--danger)' },
  paid:        { bg: 'var(--ok-soft)',  fg: 'var(--ok)' },
  cancelled:   { bg: 'var(--raise)',   fg: 'var(--sec)' },
  expired:     { bg: 'var(--raise)',   fg: 'var(--ter)' },
};

const ACTIONABLE = new Set(['pending', 'open', 'revision']);

export function StatusBadge({ status }: StatusBadgeProps) {
  const key = status.toLowerCase();
  const c = COLORS[key] ?? { bg: 'var(--raise)', fg: 'var(--sec)' };
  const pulse = ACTIONABLE.has(key);
  return (
    <span
      className={pulse ? 'status-pulse' : undefined}
      style={{
        display: 'inline-block',
        padding: '3px 10px',
        borderRadius: 8,
        background: c.bg,
        color: c.fg,
        fontSize: 12,
        fontWeight: 600,
        textTransform: 'capitalize',
        letterSpacing: '0.02em',
      }}
    >
      {status.replace(/_/g, ' ')}
    </span>
  );
}
