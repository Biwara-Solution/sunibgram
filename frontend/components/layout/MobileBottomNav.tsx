'use client';

import Link from 'next/link';
import { usePathname } from 'next/navigation';
import { Icon } from '@/components/ui/Icon';
import { useUnreadChats } from '@/hooks/chat/useUnreadChats';
import { useNotificationStore } from '@/stores/notificationStore';

interface MobileNavItem {
  id: string;
  href: string;
  icon: string;
  label: string;
}

const ITEMS: MobileNavItem[] = [
  { id: 'home',          href: '/',              icon: 'home',     label: 'Home' },
  { id: 'explore',       href: '/explore',       icon: 'explore',  label: 'Explore' },
  { id: 'notifications', href: '/notifications', icon: 'bell',     label: 'Notifications' },
  { id: 'messages',      href: '/messages',      icon: 'messages', label: 'Messages' },
];

function isActive(pathname: string, href: string): boolean {
  if (href === '/') return pathname === '/';
  return pathname === href || pathname.startsWith(href + '/');
}

export function MobileBottomNav() {
  const pathname = usePathname();
  const badges: Record<string, number> = {
    notifications: useNotificationStore((s) => s.unreadCount),
    messages: useUnreadChats(),
  };

  return (
    <nav className="mobile-bottom-nav" aria-label="Primary">
      {ITEMS.map((item) => {
        const active = isActive(pathname, item.href);
        const badge = Math.min(badges[item.id] ?? 0, 99);
        const color = active ? 'var(--text)' : 'var(--text-tertiary)';
        return (
          <Link
            key={item.id}
            href={item.href}
            className="mobile-bottom-nav-item"
            aria-label={item.label}
            aria-current={active ? 'page' : undefined}
          >
            <span style={{ position: 'relative', display: 'inline-flex' }}>
              <Icon name={item.icon} size={26} color={color} strokeWidth={active ? 2.2 : 1.8} />
              {badge > 0 && (
                <span className="mobile-bottom-nav-badge">{badge}</span>
              )}
            </span>
          </Link>
        );
      })}
    </nav>
  );
}
