'use client';

import { useQueryClient } from '@tanstack/react-query';
import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { useUnreadChats } from '@/hooks/chat/useUnreadChats';
import { activityFromTop, useNewActivityCount } from '@/hooks/useActivity';
import { useFeedFromTop } from '@/hooks/useFeedFromTop';
import { ACTIVITY, HOME, isCurrent, MESSAGES, type NavItem } from './navItems';

function useBadge(href: string): number {
  const activity = useNewActivityCount();
  const chats = useUnreadChats();
  return href === ACTIVITY.href ? activity : href === MESSAGES.href ? chats : 0;
}

interface NavLinkProps {
  item: NavItem;
  size: number;
  className?: string;
  showLabel?: boolean;
}

export function NavLink({ item, size, className, showLabel }: NavLinkProps) {
  const pathname = usePathname();
  const current = isCurrent(pathname, item.href);
  const badge = useBadge(item.href);
  const feedFromTop = useFeedFromTop();
  const queryClient = useQueryClient();
  const Icon = item.icon;

  return (
    <Link
      href={item.href}
      className={className}
      aria-current={current ? 'page' : undefined}
      aria-label={badge > 0 ? `${item.label}, ${badge} new` : item.label}
      onClick={(e) => {
        if (pathname !== item.href || (item !== HOME && item !== ACTIVITY)) return;
        e.preventDefault();
        if (item === HOME) feedFromTop();
        else activityFromTop(queryClient);
      }}
    >
      <Icon size={size} fill={current && item.fills ? 'currentColor' : 'none'} />
      {showLabel && <span className="side-label">{item.label}</span>}
      {badge > 0 && <span className="count-badge">{badge > 99 ? '99+' : badge}</span>}
    </Link>
  );
}
