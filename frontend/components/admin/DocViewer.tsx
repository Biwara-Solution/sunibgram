'use client';

import { useEffect, useRef, useState } from 'react';
import { ChevronLeft, ChevronRight } from '@/components/ui/icons';
import { renderAsync } from 'docx-preview';

interface EventDocViewerProps {
  docs: { name: string; url: string }[];
}

type DocStatus = 'idle' | 'loading' | 'ok' | 'error';

function DocViewer({ url }: { url: string }) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [status, setStatus] = useState<DocStatus>('idle');
  const [message, setMessage] = useState('');

  useEffect(() => {
    let cancelled = false;
    const container = containerRef.current;
    if (!container) return;

    setStatus('loading');
    container.innerHTML = '';

    fetch(url)
      .then((r) => {
        if (!r.ok) throw new Error(`Failed to fetch document (${r.status})`);
        return r.blob();
      })
      .then((blob) => {
        if (cancelled) return;
        return renderAsync(blob, container, undefined, {
          className: 'docx',
          inWrapper: true,
          ignoreWidth: false,
          ignoreHeight: false,
          breakPages: true,
          experimental: true,
          useBase64URL: true,
        });
      })
      .then(() => {
        if (!cancelled) setStatus('ok');
      })
      .catch((err: unknown) => {
        if (cancelled) return;
        setMessage(err instanceof Error ? err.message : 'Unknown error');
        setStatus('error');
      });

    return () => {
      cancelled = true;
    };
  }, [url]);

  return (
    <div
      style={{
        position: 'relative',
        width: '100%',
        height: '70vh',
        border: '1px solid var(--line)',
        borderRadius: 12,
        overflow: 'auto',
        background: 'var(--raise)',
        boxSizing: 'border-box',
      }}
    >
      {(status === 'loading' || status === 'idle') && (
        <div style={overlayStyle('var(--ter)')}>Loading document…</div>
      )}
      {status === 'error' && (
        <div style={overlayStyle('var(--danger)')}>
          Could not render document: {message}
        </div>
      )}
      <div
        ref={containerRef}
        style={{ display: status === 'ok' ? 'block' : 'none', padding: '16px 0' }}
      />
    </div>
  );
}

function overlayStyle(color: string): React.CSSProperties {
  return {
    position: 'absolute',
    inset: 0,
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    color,
    fontSize: 14,
    textAlign: 'center',
    padding: 24,
  };
}

export function EventDocViewer({ docs }: EventDocViewerProps) {
  const [idx, setIdx] = useState(0);

  if (docs.length === 0) {
    return (
      <div
        style={{
          padding: 24,
          textAlign: 'center',
          color: 'var(--ter)',
          border: '1px dashed var(--line)',
          borderRadius: 12,
        }}
      >
        No documents attached.
      </div>
    );
  }

  const { name, url } = docs[idx];

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 12 }}>
        <span style={{ fontSize: 13, color: 'var(--sec)', fontWeight: 500 }}>
          {name}
          {docs.length > 1 && `, ${idx + 1} of ${docs.length}`}
        </span>
        <div style={{ display: 'flex', gap: 6 }}>
          <button
            type="button"
            onClick={() => setIdx((i) => Math.max(0, i - 1))}
            disabled={idx === 0}
            style={{
              width: 36, height: 36, borderRadius: 8,
              border: '1px solid var(--line)', background: 'transparent',
              color: 'var(--text)', display: 'flex', alignItems: 'center',
              justifyContent: 'center', cursor: idx === 0 ? 'not-allowed' : 'pointer',
              opacity: idx === 0 ? 0.4 : 1,
            }}
            aria-label="Previous document"
          >
            <ChevronLeft size={18} />
          </button>
          <button
            type="button"
            onClick={() => setIdx((i) => Math.min(docs.length - 1, i + 1))}
            disabled={idx === docs.length - 1}
            style={{
              width: 36, height: 36, borderRadius: 8,
              border: '1px solid var(--line)', background: 'transparent',
              color: 'var(--text)', display: 'flex', alignItems: 'center',
              justifyContent: 'center',
              cursor: idx === docs.length - 1 ? 'not-allowed' : 'pointer',
              opacity: idx === docs.length - 1 ? 0.4 : 1,
            }}
            aria-label="Next document"
          >
            <ChevronRight size={18} />
          </button>
          <a
            href={url}
            target="_blank"
            rel="noopener noreferrer"
            style={{
              padding: '0 14px', height: 36, borderRadius: 8,
              border: '1px solid var(--line)', background: 'transparent',
              color: 'var(--text)', fontSize: 13, fontWeight: 500,
              display: 'inline-flex', alignItems: 'center', textDecoration: 'none',
            }}
          >
            Open
          </a>
        </div>
      </div>

      {/* The browser shows a PDF itself. Only a new Word file can be drawn here. */}
      {/\.docx$/i.test(name) && <DocViewer key={url} url={url} />}
    </div>
  );
}
