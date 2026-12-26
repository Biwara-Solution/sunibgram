import type { FeatureText } from '#lib/features/about/texts/page.ts';

export const communities: FeatureText = {
  title: 'Communities on Sunibgram: a place for your club, class or hobby',
  description:
    'Start a community for a club, a class or a hobby. Open it to everyone or accept members yourself, write your own rules, and keep the talk in one place.',
  heading: 'A room for every club.',
  lead: 'A class group, a film club, the people you play badminton with. Each gets its own page, its own rules and its own admins.',
  onPage: 'On this page',
  sections: [
    {
      id: 'joining',
      tab: 'Joining',
      scene: 'communities',
      name: 'Public or private',
      text: 'Everyone can read a public community and join it with one press. A private one asks its admins first, and only members read the posts.',
      points: [
        'A lock beside the name marks a private community',
        'Your request waits until an admin answers it',
        'You can leave whenever you want',
      ],
      demo: 'Someone asks to join a private community, joins a public one and opens it',
    },
    {
      id: 'finding',
      tab: 'Finding one',
      scene: 'finding',
      name: 'Find one that fits',
      text: 'Search by name, or go through a category such as Arts, Career, Gaming, Sports or Volunteering.',
      points: [
        'Read the description and the rules before you join',
        'See who is in it',
        'No match? Start your own with the plus',
      ],
      demo: 'The list is narrowed to Arts, and a community from it is opened and joined',
    },
    {
      id: 'posts',
      tab: 'Posts',
      scene: 'members',
      name: 'Posts for members',
      text: 'What you write there shows the name of the community. In a private one, it stays with the members.',
      points: [
        'Sort by newest or by top',
        'All photos and videos of a community are on one tab',
        'Events of a community have their own tab',
      ],
      demo: 'A member writes a post in a community, and it appears at the top',
    },
    {
      id: 'admins',
      tab: 'Admins',
      scene: 'admins',
      name: 'Admins keep it in order',
      text: 'Who starts a community is its first admin, and can make other members admin too.',
      points: [
        'Accept or decline requests',
        'Pin one post that everyone should see',
        'Take out a post, remove a member, or ban someone with a reason',
      ],
      demo: 'An admin accepts two requests and pins a post',
    },
  ],
  limits: {
    title: 'Before you start one.',
    rows: [
      { name: 'Name', text: 'Up to 50 characters.' },
      { name: 'Category', text: 'One, so people can find it.' },
      { name: 'What it is for', text: 'Up to 2,000 characters. The first two sentences do most of the work.' },
      { name: 'Who can join', text: 'Everyone, or only people that an admin accepts.' },
      { name: 'Rules', text: 'Up to ten, in your own words. One is enough to start.' },
      { name: 'Who can start one', text: 'Everyone with an account.' },
    ],
  },
};
