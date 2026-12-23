import { Ask } from '@/components/ui/Modal';

interface DangerConfirmModalProps {
  open: boolean;
  title: string;
  description?: string;
  /** When set, user must type this exact value to enable confirm button. */
  confirmText?: string;
  confirmLabel: string;
  busy?: boolean;
  onConfirm: () => void;
  onClose: () => void;
}

export function DangerConfirmModal({
  open, title, description, confirmText, confirmLabel, busy, onConfirm, onClose,
}: DangerConfirmModalProps) {
  if (!open) return null;
  return (
    <Ask
      title={title}
      text={description}
      ok={confirmLabel}
      typeToConfirm={confirmText}
      danger
      busy={busy}
      onOk={onConfirm}
      onClose={onClose}
    />
  );
}
