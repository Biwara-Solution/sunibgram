import { Bug, Hammer } from '@/components/ui/icons';

const TYPE_LABEL: Record<string, string> = {
  bug: 'Bug',
  feature_request: 'Feature',
};

export function AdminFeedbackTypeBadge({ type }: { type: string }) {
  const isBug = type === 'bug';
  const color = isBug ? 'var(--danger)' : 'var(--link)';
  const Glyph = isBug ? Bug : Hammer;

  return (
    <span
      style={{
        display: 'inline-flex',
        alignItems: 'center',
        gap: 5,
        color,
        fontSize: 11,
        fontWeight: 600,
        letterSpacing: '-0.005em',
        lineHeight: 1,
      }}
    >
      <Glyph size={12} strokeWidth={2} />
      {TYPE_LABEL[type] ?? type}
    </span>
  );
}

const STATUS_DOT: Record<string, string> = {
  open: 'var(--sec)',
  planned: 'var(--link)',
  in_progress: 'var(--warn)',
  resolved: 'var(--ok)',
  rejected: 'var(--ter)',
  dismissed: 'var(--ter)',
};

function statusLabel(status: string): string {
  return status
    .split('_')
    .map((w) => w.charAt(0).toUpperCase() + w.slice(1))
    .join(' ');
}

export function AdminFeedbackStatusBadge({ status }: { status: string }) {
  return (
    <span
      style={{
        display: 'inline-flex',
        alignItems: 'center',
        gap: 6,
        padding: '3px 9px',
        borderRadius: 8,
        background: 'var(--raise)',
        border: '1px solid var(--line)',
        color: 'var(--sec)',
        fontSize: 11,
        fontWeight: 600,
        letterSpacing: '-0.005em',
        lineHeight: 1,
      }}
    >
      <span
        aria-hidden
        style={{
          width: 6,
          height: 6,
          borderRadius: '50%',
          background: STATUS_DOT[status] ?? 'var(--ter)',
        }}
      />
      {statusLabel(status)}
    </span>
  );
}
