import type { ChatRoom, LastMessagePreview } from './room.ts';
import { nameOf } from '#lib/ui/text/names.ts';

const DAY = 86_400_000;
const format = (date: Date, options: Intl.DateTimeFormatOptions) => date.toLocaleDateString('en-GB', options);

export const clock = (date: Date) => date.toLocaleTimeString('en-GB', { hour: '2-digit', minute: '2-digit' });

function daysAgo(date: Date, now: Date): number {
  const midnight = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  return Math.round((midnight(now) - midnight(date)) / DAY);
}

/** "14:32" today, "Tue" this week, "12 Dec" this year, "Dec 2025" before. */
export function shortWhen(date: Date, now = new Date()): string {
  const days = daysAgo(date, now);
  if (days <= 0) return clock(date);
  if (days < 7) return format(date, { weekday: 'short' });
  if (date.getFullYear() === now.getFullYear()) return format(date, { day: 'numeric', month: 'short' });
  return format(date, { month: 'short', year: 'numeric' });
}

/** The line between two days in a conversation. */
export function dayText(date: Date, now = new Date()): string {
  const days = daysAgo(date, now);
  if (days <= 0) return 'Today';
  if (days === 1) return 'Yesterday';
  if (days < 7) return format(date, { weekday: 'long' });
  const year = date.getFullYear() === now.getFullYear() ? undefined : 'numeric';
  return format(date, { day: 'numeric', month: 'long', year });
}

/** What a message without text holds. */
export function thingIn(m: Pick<LastMessagePreview, 'gif_url' | 'media_type' | 'shared_post'>): string {
  if (m.gif_url) return 'a GIF';
  if (m.shared_post) return 'a post';
  if (m.media_type?.startsWith('video/')) return 'a video';
  if (m.media_type?.startsWith('audio/')) return 'a voice note';
  return 'a photo';
}

export const roomName = (room: ChatRoom) => nameOf(room.type === 'group' ? room.name : room.other_user?.username);

export function lastLine({ type, last_message: last }: ChatRoom, myId?: number): string {
  if (!last) return 'No messages yet';
  const who = last.sender_id === myId ? 'You' : type === 'group' ? nameOf(last.sender_username) : '';
  if (last.message) return who ? `${who}: ${last.message}` : last.message;
  return who ? `${who} sent ${thingIn(last)}` : `Sent ${thingIn(last)}`;
}

export const peopleCount = (n: number) => (n === 1 ? '1 person' : `${n} people`);
