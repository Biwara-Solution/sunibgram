import { getBlockedPeople } from '#lib/services/blocks.ts';
import { getMutedPeople } from '#lib/services/mutes.ts';

export const PATH = '/settings/blocked';

export const LISTS = {
  block: {
    tab: 'Blocked',
    href: PATH,
    key: 'blocked-users',
    load: getBlockedPeople,
    undo: 'Unblock',
    empty: 'You have not blocked anyone',
    how: 'Block someone from the menu on their profile.',
  },
  mute: {
    tab: 'Muted',
    href: `${PATH}?tab=muted`,
    key: 'muted-users',
    load: getMutedPeople,
    undo: 'Unmute',
    empty: 'You have not muted anyone',
    how: 'Mute someone from the menu on their profile. They do not hear about it.',
  },
};

export type Kind = keyof typeof LISTS;
