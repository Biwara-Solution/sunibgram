'use client';

import * as React from 'react';
import { X } from '@/components/ui/icons';
import { DialogShell } from './Modal';
import { cn } from '@/lib/utils';

interface DialogContextValue {
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

const DialogContext = React.createContext<DialogContextValue | null>(null);

export function Dialog({
  open,
  onOpenChange,
  children,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  children: React.ReactNode;
}) {
  return (
    <DialogContext.Provider value={{ open, onOpenChange }}>
      {children}
    </DialogContext.Provider>
  );
}

function useDialogContext() {
  const value = React.useContext(DialogContext);
  if (value === null) {
    throw new Error('Dialog components must be used within <Dialog />');
  }
  return value;
}

export function DialogContent({ children }: { className?: string; children: React.ReactNode }) {
  const { open, onOpenChange } = useDialogContext();
  if (!open) return null;
  return (
    <DialogShell width={480} onClose={() => onOpenChange(false)}>
      <div className="dialog-frame">{children}</div>
    </DialogShell>
  );
}

interface DialogHeaderProps extends React.HTMLAttributes<HTMLDivElement> {
  showClose?: boolean;
}

export function DialogHeader({ className, showClose = true, children, ...props }: DialogHeaderProps) {
  const { onOpenChange } = useDialogContext();
  return (
    <div className={cn('admin-modal-header', className)} {...props}>
      <div className="admin-modal-header-text">{children}</div>
      {showClose && (
        <button
          type="button"
          aria-label="Close dialog"
          onClick={() => onOpenChange(false)}
          className="admin-modal-close"
        >
          <X size={18} />
        </button>
      )}
    </div>
  );
}

export function DialogTitle({
  className,
  ...props
}: React.HTMLAttributes<HTMLHeadingElement>) {
  return <h2 className={cn('text-lg font-semibold tracking-tight', className)} {...props} />;
}

export function DialogDescription({
  className,
  ...props
}: React.HTMLAttributes<HTMLParagraphElement>) {
  return (
    <p
      className={cn('mt-1 text-sm leading-6', className)}
      style={{ color: 'var(--sec)' }}
      {...props}
    />
  );
}

export function DialogBody({
  className,
  ...props
}: React.HTMLAttributes<HTMLDivElement>) {
  return <div className={cn('admin-modal-body hide-scrollbar', className)} {...props} />;
}

export function DialogFooter({
  className,
  ...props
}: React.HTMLAttributes<HTMLDivElement>) {
  return <div className={cn('admin-modal-footer', className)} {...props} />;
}
