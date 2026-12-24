'use client';

import { useEffect, useId, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { createPortal } from 'react-dom';
import { offWhile } from '@/lib/offWhile';

interface DialogShellProps {
  labelledBy?: string;
  label?: string;
  className?: string;
  width?: number;
  onClose: () => void;
  children: ReactNode;
}

/**
 * The browser's own dialog: it keeps the keyboard inside, closes on Escape and gives focus back.
 * Render it only while it is open.
 */
export function DialogShell({ labelledBy, label, className = 'dialog', width, onClose, children }: DialogShellProps) {
  const ref = useRef<HTMLDialogElement>(null);
  const pressedOutside = useRef(false);
  const isViewer = className === 'viewer';
  const latestClose = useRef(onClose);
  useEffect(() => void (latestClose.current = onClose));

  // A photo covers the whole screen, so Back closes it and stays on the page.
  useEffect(() => {
    if (!isViewer) return;
    const back = () => latestClose.current();
    const start = setTimeout(() => {
      history.pushState({ viewer: true }, '');
      window.addEventListener('popstate', back);
    });
    return () => {
      clearTimeout(start);
      window.removeEventListener('popstate', back);
      if (history.state?.viewer) history.back();
    };
  }, [isViewer]);

  useLayoutEffect(() => {
    const dialog = ref.current;
    const opener = document.activeElement;
    dialog?.showModal();
    // The browser picks the first button, and React's autoFocus comes too early for a closed dialog.
    dialog?.querySelector<HTMLElement>('[data-autofocus]')?.focus();
    return () => {
      dialog?.close();
      // Two windows that close together: the first one could not give the focus back under the second.
      requestAnimationFrame(() => {
        if (document.activeElement === document.body && opener instanceof HTMLElement) opener.focus({ preventScroll: true });
      });
    };
  }, []);

  return createPortal(
    <dialog
      ref={ref}
      className={className}
      aria-labelledby={labelledBy}
      aria-label={label}
      style={{ maxWidth: width }}
      onCancel={(e) => {
        e.stopPropagation();
        // A file field inside a dialog sends cancel as well.
        if (e.target !== e.currentTarget) return;
        e.preventDefault();
        onClose();
      }}
      // A dialog can belong to a post that opens on click, so its events stay here.
      onKeyDown={(e) => e.stopPropagation()}
      onPointerDown={(e) => {
        pressedOutside.current = e.target === e.currentTarget;
      }}
      onClick={(e) => {
        e.stopPropagation();
        if (e.target === e.currentTarget && pressedOutside.current) onClose();
      }}
    >
      {children}
    </dialog>,
    document.body,
  );
}

interface ModalProps {
  title: string;
  closeLabel?: string;
  /** Sits at the right of the title. */
  action?: ReactNode;
  footer?: ReactNode;
  width?: number;
  className?: string;
  onClose: () => void;
  children: ReactNode;
}

export function Modal({ title, closeLabel = 'Close', action, footer, width = 580, className, onClose, children }: ModalProps) {
  const id = useId();
  return (
    <DialogShell labelledBy={id} className={className} width={width} onClose={onClose}>
      <div className="dialog-frame">
        <header className="dialog-head">
          <button type="button" className="button is-plain" onClick={onClose}>
            {closeLabel}
          </button>
          <h2 id={id}>{title}</h2>
          <span>{action}</span>
        </header>
        <div className="dialog-body">{children}</div>
        {footer && <footer className="dialog-foot">{footer}</footer>}
      </div>
    </DialogShell>
  );
}

interface AskProps {
  title: string;
  text?: ReactNode;
  /** Repeats the action, for example "Delete post". */
  ok: string;
  danger?: boolean;
  /** A second answer, between Cancel and the action. */
  other?: { label: string; onClick: () => void };
  /** In place of "Cancel". */
  no?: string;
  busy?: boolean;
  error?: string;
  /** The reader has to type this first. Only for actions that delete a lot. */
  typeToConfirm?: string;
  /** Fields that belong to the question. */
  children?: ReactNode;
  onOk: () => void;
  onClose: () => void;
}

/** A question before an action that is hard to undo. */
export function Ask({ title, text, ok, danger, other, no = 'Cancel', busy, error, typeToConfirm, children, onOk, onClose }: AskProps) {
  const id = useId();
  const [typed, setTyped] = useState('');
  return (
    <DialogShell labelledBy={id} width={420} onClose={onClose}>
      <form
        className="ask"
        onSubmit={(e) => {
          e.preventDefault();
          onOk();
        }}
      >
        <h2 id={id}>{title}</h2>
        {text && <p>{text}</p>}
        {children}
        {typeToConfirm && (
          <label className="field">
            <span>
              Type <b>{typeToConfirm}</b> to confirm
            </span>
            <input value={typed} autoComplete="off" onChange={(e) => setTyped(e.target.value)} />
          </label>
        )}
        {error && (
          <p role="alert" className="error-text">
            {error}
          </p>
        )}
        <div className="ask-buttons">
          <button type="button" className="button" onClick={onClose}>
            {no}
          </button>
          {other && (
            <button type="button" className="button" onClick={other.onClick}>
              {other.label}
            </button>
          )}
          <button
            type="submit"
            className={`button ${danger ? 'is-danger' : 'is-solid'}`}
            {...offWhile(busy || (!!typeToConfirm && typed.trim() !== typeToConfirm))}
          >
            {ok}
          </button>
        </div>
      </form>
    </DialogShell>
  );
}
