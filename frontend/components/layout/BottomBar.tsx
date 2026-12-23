'use client';

import { Plus } from '@/components/ui/icons';
import { useComposeStore } from '@/stores/composeStore';
import { ACTIVITY, HOME, MESSAGES, PROFILE } from './navItems';
import { NavLink } from './NavLink';

export function BottomBar() {
  const openCompose = useComposeStore((s) => s.openCompose);
  return (
    <nav aria-label="Main" className="bottom-bar">
      <NavLink item={{ ...HOME, label: 'Home' }} size={25} />
      <NavLink item={MESSAGES} size={25} />
      <button type="button" aria-label="New post" className="is-new" onClick={openCompose}>
        <Plus size={25} />
      </button>
      <NavLink item={ACTIVITY} size={25} />
      <NavLink item={PROFILE} size={25} />
    </nav>
  );
}
