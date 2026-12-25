import type { AlgorithmText } from '#lib/features/about/texts/page.ts';

// The order follows the numbers in backend/src/features/posts/for_you/rank.rs. Change this page when they change.
export const algorithm: AlgorithmText = {
  title: 'How the feed works on Sunibgram: what decides the order of For you',
  description:
    'For you is a formula, not an AI model. See what moves a post up or down, how long it stays strong, and how to correct what you get.',
  heading: 'How the feed works.',
  lead: 'For you guesses which posts you would answer, share or save, and shows those first. Following does not guess. It shows the people you follow, newest first.',
  onPage: 'On this page',
  sections: [
    {
      id: 'why',
      tab: 'Ask why',
      scene: 'why',
      name: 'Ask a post why it is there',
      text: 'Open the menu of a post in For you and choose Why you see this. It tells you the reason in one sentence.',
      points: [
        'You often answer this person',
        'It is from a community or a faculty of yours',
        'People you follow liked it',
      ],
      demo: 'The menu of two posts is opened, and each says why it is in the feed',
    },
    {
      id: 'correct',
      tab: 'Correct it',
      scene: 'hide',
      name: 'Tell it when it is wrong',
      text: 'Choose Not interested in the same menu. The post goes away, and you get fewer like it.',
      points: [
        'You can undo it right after',
        'Block or mute someone, and their posts stay out of your feed',
        'Following is always one press away',
      ],
      demo: 'A post is marked as not interesting, leaves the feed, and comes back with Undo',
    },
  ],
  weights: {
    id: 'points',
    tab: 'Points',
    name: 'What each thing counts.',
    text: 'For every post, the app estimates how likely you are to do each of these. Then it counts the points and puts the highest post first.',
    up: 'Moves it up',
    down: 'Moves it down',
    rows: [
      { key: 'reply', name: 'You answer it', text: 'Talk is the point of the app.' },
      { key: 'share', name: 'You share it', text: 'Sending a post to a friend says a lot.' },
      { key: 'follow', name: 'You follow the author', text: 'You want more from this person.' },
      { key: 'save', name: 'You save it', text: 'You want it again later.' },
      { key: 'profile', name: 'You open the profile', text: 'You wanted to know who wrote it.' },
      { key: 'time', name: 'You stay on it', text: 'Only while the post is on your screen.' },
      { key: 'like', name: 'You like it', text: 'Likes are easy.' },
      { key: 'skip', name: 'You scroll past', text: 'It was not for you.' },
      { key: 'hide', name: 'You choose Not interested', text: 'You said so yourself.' },
      { key: 'report', name: 'You report it', text: 'More likely when others already did.' },
    ],
    note: 'These are the numbers in the code of the app. When they change, this page changes too.',
  },
  age: {
    id: 'age',
    tab: 'Age',
    name: 'Twelve hours, and half is left.',
    text: 'A post gets weaker as it gets older. A good one from this morning can still beat a dull one from now.',
    label: 'Hours since it was posted',
    now: 'After {hours} hours: {part}% of its strength',
  },
  turns: {
    id: 'turns',
    tab: 'Turns',
    name: 'Everyone waits for their turn.',
    text: 'Someone who posts all day does not fill your screen, and someone who is new gets a chance.',
    first: 'Has the highest post',
    again: 'Is back after others had a turn. Three is the least.',
    fresh: 'The fifth place is kept for a new post that few people have seen',
  },
  also: {
    title: 'What else you should know.',
    rows: [
      { name: 'Repeats', text: 'A post drops each time it passes your screen. After three times it goes to the end.' },
      { name: 'Memory', text: 'We keep which posts you saw for 30 days, then delete it.' },
      { name: 'Messages', text: 'For you never uses them.' },
      { name: 'AI', text: 'There is no AI model in the feed. It is a formula.' },
    ],
  },
};
