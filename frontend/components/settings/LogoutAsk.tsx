'use client';

import { useState } from 'react';
import { Ask } from '@/components/ui/Modal';
import { useLogout } from '@/hooks/useLogout';

export function LogoutAsk({ onClose }: { onClose: () => void }) {
  const logout = useLogout();
  const [busy, setBusy] = useState(false);
  return (
    <Ask
      title="Log out on this device?"
      text="You need your password to log in again."
      ok="Log out"
      busy={busy}
      onOk={() => {
        setBusy(true);
        void logout();
      }}
      onClose={onClose}
    />
  );
}
