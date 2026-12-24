'use client';

import { Avatar } from '@/components/shared/Avatar';
import { useMyProfile } from '@/hooks/useMyProfile';
import { useAuthStore } from '@/stores/authStore';
import { useComposeStore } from '@/stores/composeStore';

/** Looks like a field, opens the window for a new post. */
export function ComposerRow() {
  const username = useAuthStore((s) => s.user?.username) ?? '';
  const { data: profile } = useMyProfile();
  const openCompose = useComposeStore((s) => s.openCompose);
  return (
    <button type="button" className="composer-row" onClick={openCompose}>
      <Avatar username={username} avatarUrl={profile?.avatar} size={36} />
      <span>What is happening on campus?</span>
      <span aria-hidden="true" className="button is-small">
        Post
      </span>
    </button>
  );
}
