import type { Language } from '#lib/features/about/language/language.ts';

/** Everything the demos can show, and the page of the app where each begins. */
export const SCENES = {
  feed: '/',
  reply: '/thread/104',
  repost: '/',
  poll: '/',
  day: '/',
  insights: '/insights',
  communities: '/communities',
  finding: '/communities',
  members: '/communities/21',
  admins: '/communities/22?tab=requests',
  events: '/events',
  official: '/events',
  ownEvent: '/events',
  talk: '/events/e1',
  going: '/events',
  messages: '/messages',
  media: '/messages?room=31',
  groups: '/messages',
  changes: '/messages?room=32',
  faculty: '/faculty',
  ownFeed: '/',
  columns: '/columns',
  saved: '/',
  why: '/',
  hide: '/',
};
export type SceneName = keyof typeof SCENES;

/** The whole app in one round. Many people see only the start, so it begins with what they open every day. */
export const TOUR: SceneName[] = [
  'feed',
  'reply',
  'poll',
  'communities',
  'members',
  'events',
  'messages',
  'media',
  'repost',
  'day',
  'saved',
  'groups',
  'ownEvent',
  'admins',
  'faculty',
  'ownFeed',
  'insights',
  'columns',
];

/** What the page tells the frame. The scenes play one after the other, then from the top again. */
export interface ToFrame {
  start?: { scenes: SceneName[]; language: Language };
  play?: boolean;
  theme?: 'white' | 'black';
}

/** What the frame tells the page, once the app is there. */
export type FromFrame = { demo: 'ready' };
