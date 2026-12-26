import type { FeatureText } from '#lib/features/about/texts/page.ts';

export const events: FeatureText = {
  title: 'Events on Sunibgram: what is on at your campus',
  description:
    'See what is happening on campus, join it and talk about it. Every student can add an event. Official ones are checked by an admin before they appear.',
  heading: 'See what is on this week.',
  lead: 'Talks, matches, board games in the canteen. Everything has a time, a place and someone who organises it.',
  onPage: 'On this page',
  sections: [
    {
      id: 'official',
      tab: 'Official',
      scene: 'official',
      name: 'Official events are checked',
      text: 'The organiser attaches a document from the campus or the faculty. An admin reads it before the event appears.',
      points: [
        'A mark shows that the event is official',
        'Everyone who can open the event can open the document',
        'The organiser hears the answer in Activity',
      ],
      demo: 'An official event is filled in with a document and sent for review',
    },
    {
      id: 'your-own',
      tab: 'Your own',
      scene: 'ownEvent',
      name: 'Add one yourself',
      text: 'A title, a place and a time are enough. It is on the calendar at once, and nobody checks it first.',
      points: [
        'Choose which campuses it is for',
        'Invite people with a message',
        'Cancel it, and everyone who is going gets to know',
      ],
      demo: 'An event for board games is made, and two people are invited',
    },
    {
      id: 'talk',
      tab: 'Questions',
      scene: 'talk',
      name: 'Ask before you go',
      text: 'Every event has its own posts, for the question about the dress code or the photos afterwards.',
      points: [
        'The organiser can pin one post on top',
        'Sort by newest or by top',
        'Join, and you find the event again under Joined',
      ],
      demo: 'Someone joins an event and writes a question in it',
    },
    {
      id: 'going',
      tab: 'Your plans',
      scene: 'going',
      name: 'Keep track of your plans',
      text: 'Press Join, and the event is on your list. Changed your mind? The same button takes you off it.',
      points: [
        'See only the events you joined',
        'Look at one campus at a time',
        'Only the organiser sees how many people are going',
      ],
      demo: 'Two events are joined, and the list is narrowed to those two',
    },
  ],
  limits: {
    title: 'What an event needs.',
    rows: [
      { name: 'Kind', text: 'Official needs a document as PDF or Word file, and the yes of an admin.' },
      { name: 'Start and end', text: 'Both are needed.' },
      { name: 'Place', text: 'A room, a hall, or a table in the canteen.' },
      { name: 'Details', text: 'Up to 2,000 characters. Say what people should bring.' },
      { name: 'Campus', text: 'At least one.' },
      { name: 'Afterwards', text: 'You can change the event or cancel it.' },
    ],
  },
};
