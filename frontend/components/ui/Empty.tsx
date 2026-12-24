import type { ReactNode } from 'react';

interface EmptyProps {
  title: string;
  text?: ReactNode;
  icon?: ReactNode;
  /** One or two buttons that help. */
  children?: ReactNode;
}

/** For a list with nothing in it, a page that did not load, and a page the reader may not see. */
export function Empty({ title, text, icon, children }: EmptyProps) {
  return (
    <div className="empty">
      {icon}
      <h2>{title}</h2>
      {text && <p>{text}</p>}
      {children && <div style={{ display: 'flex', flexWrap: 'wrap', justifyContent: 'center', gap: 10 }}>{children}</div>}
    </div>
  );
}
