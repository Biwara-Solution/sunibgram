'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { useUnreadChats } from '@/hooks/chat/useUnreadChats';
import { useFeedFromTop } from '@/hooks/useFeedFromTop';
import { useNotificationStore } from '@/stores/notificationStore';
import { ACTIVITY, HOME, isCurrent, MESSAGES, type NavItem } from './navItems';

function useBadge(href: string): number {
  const activity = useNotificationStore((s) => s.unreadCount);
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
  const Icon = item.icon;

  return (
    <Link
      href={item.href}
      className={className}
      aria-current={current ? 'page' : undefined}
      aria-label={badge > 0 ? `${item.label}, ${badge} new` : item.label}
      onClick={(e) => {
        if (item.href !== HOME.href || pathname !== HOME.href) return;
        e.preventDefault();
        feedFromTop();
      }}
    >
      <Icon size={size} fill={current && item.fills ? 'currentColor' : 'none'} />
      {showLabel && <span className="side-label">{item.label}</span>}
      {badge > 0 && <span className="count-badge">{badge > 99 ? '99+' : badge}</span>}
    </Link>
  );
}
