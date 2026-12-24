import { Bell, Bookmark, CalendarDays, Heart, Home, MessageSquare, Search, User, Users, type AppIconType } from '@/components/ui/icons';

export interface NavItem {
  href: string;
  label: string;
  icon: AppIconType;
  /** These four fill in when they are the current page. */
  fills?: boolean;
}

export const HOME: NavItem = { href: '/', label: 'For you', icon: Home, fills: true };
export const MESSAGES: NavItem = { href: '/messages', label: 'Messages', icon: MessageSquare, fills: true };
export const ACTIVITY: NavItem = { href: '/notifications', label: 'Activity', icon: Bell, fills: true };
export const PROFILE: NavItem = { href: '/profile', label: 'Profile', icon: User, fills: true };
export const SEARCH: NavItem = { href: '/explore', label: 'Search', icon: Search };
export const COMMUNITIES: NavItem = { href: '/communities', label: 'Communities', icon: Users };
export const EVENTS: NavItem = { href: '/events', label: 'Events', icon: CalendarDays };
export const SAVED: NavItem = { href: '/bookmarks', label: 'Saved', icon: Bookmark };
export const LIKED: NavItem = { href: '/liked', label: 'Liked', icon: Heart };

export const MAIN_NAV = [HOME, SEARCH, MESSAGES, ACTIVITY, COMMUNITIES, EVENTS, PROFILE];

/** Under the feeds that the student can put in order. */
export const OWN_POSTS = [
  { href: SAVED.href, label: SAVED.label },
  { href: LIKED.href, label: LIKED.label },
  { href: '/settings/archive', label: 'Archive' },
];

/** `/profile` is the reader's own page, so someone else's profile does not mark it. Their insights belong to it. */
export function isCurrent(pathname: string, href: string): boolean {
  if (href === PROFILE.href && /^\/insights(\/|$)/.test(pathname)) return true;
  return pathname === href || (href !== '/' && href !== PROFILE.href && pathname.startsWith(`${href}/`));
}
