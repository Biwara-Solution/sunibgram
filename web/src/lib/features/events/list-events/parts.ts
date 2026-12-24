export const TABS = { upcoming: 'Coming up', now: 'Now', past: 'Past' };

export type When = keyof typeof TABS;

export const SHOW = { '': 'All events', joined: 'Joined events', mine: 'Your events' };

export type Show = keyof typeof SHOW;

export function address({ when, show, campus }: { when: When; show: Show; campus: string }) {
  const query = new URLSearchParams();
  if (when !== 'upcoming') query.set('tab', when);
  if (show) query.set('show', show);
  if (campus) query.set('campus', campus);
  return query.size ? `/events?${query}` : '/events';
}
