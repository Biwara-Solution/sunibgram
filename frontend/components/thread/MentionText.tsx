import type { ReactNode } from 'react';
import Link from 'next/link';

const TOKEN_RE = /(https?:\/\/[^\s<]*[^\s<.,:;!?'")\]])|(@\[[a-zA-Z0-9_.]+\|\d+\])|(#[a-zA-Z0-9_]+)|(@all\b)/gi;
const RICH_MENTION_RE = /^@\[([a-zA-Z0-9_.]+)\|(\d+)\]$/;
const HASHTAG_RE = /^#[a-zA-Z0-9_]+$/;

/** Marks the words that the reader searched for. */
function plain(text: string, found: string, key: number): ReactNode {
  if (!found) return <span key={key}>{text}</span>;
  const parts = text.split(new RegExp(`(${found.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})`, 'gi'));
  return <span key={key}>{parts.map((part, i) => (i % 2 ? <mark key={i}>{part}</mark> : part))}</span>;
}

export function renderRichContent(content: string, found = ''): ReactNode[] {
  const out: ReactNode[] = [];
  let lastIdx = 0;
  let key = 0;
  let m: RegExpExecArray | null;
  TOKEN_RE.lastIndex = 0;

  while ((m = TOKEN_RE.exec(content)) !== null) {
    if (m.index > lastIdx) {
      out.push(plain(content.slice(lastIdx, m.index), found, key++));
    }
    const token = m[0];
    const mention = token.match(RICH_MENTION_RE);
    if (mention) {
      const [, username, userId] = mention;
      out.push(
        <Link
          key={key++}
          href={`/profile/${userId}`}
          prefetch={false}
          onClick={(e) => e.stopPropagation()}
          style={{ color: 'var(--link)' }}
          className="mention-link"
        >
          @{username}
        </Link>
      );
    } else if (/^https?:/i.test(token)) {
      out.push(
        <a
          key={key++}
          href={token}
          target="_blank"
          rel="noopener noreferrer nofollow"
          onClick={(e) => e.stopPropagation()}
          style={{ color: 'var(--link)' }}
          className="mention-link"
        >
          {token.replace(/^https?:\/\/(www\.)?/i, '')}
        </a>
      );
    } else if (HASHTAG_RE.test(token)) {
      out.push(
        <Link
          key={key++}
          href={`/explore?q=${encodeURIComponent(token)}`}
          prefetch={false}
          onClick={(e) => e.stopPropagation()}
          style={{ color: 'var(--link)' }}
          className="mention-link"
        >
          {token}
        </Link>
      );
    } else if (token.toLowerCase() === '@all') {
      // "tag everyone" — blue tag, no profile link.
      out.push(
        <span key={key++} className="mention-link" style={{ color: 'var(--link)' }}>
          {token}
        </span>
      );
    } else {
      out.push(plain(token, found, key++));
    }
    lastIdx = m.index + token.length;
  }

  if (lastIdx < content.length) {
    out.push(plain(content.slice(lastIdx), found, key++));
  }

  return out;
}
