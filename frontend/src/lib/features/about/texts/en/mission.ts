import type { MissionText } from '#lib/features/about/texts/page.ts';

export const mission: MissionText = {
  title: 'Our mission: a social network the size of a campus, Sunibgram',
  description:
    'Sunibgram wants campus students in Indonesia to know who they are talking to. What we want for campus, and what it changes in the app.',
  heading: 'Know who you are talking to.',
  lead: 'We want campus students in Indonesia to have a place online where the people are the ones they meet in the hallway.',
  question: {
    text: 'Does anyone know when room 412 is free?',
    answers: [
      'On a big social network, this question goes to people who have never seen the building.',
      'On a campus, somebody is sitting in that room.',
    ],
    circle:
      'So we keep the circle small. You join with the email of your campus, and your faculty stands beside your name.',
  },
  promises: {
    title: 'What that changes in the app.',
    shown: [
      { name: 'One door', text: 'Every account was opened with a campus email and a code. Every post shows who wrote it, and from which faculty.' },
      { name: 'No hidden order', text: 'A post can tell you why you see it, and Following is always newest first.', to: '/about/algorithm', link: 'How the feed works' },
      { name: 'Your clubs', text: 'Members run their communities. They write the rules, and they decide who comes in.', to: '/about/communities', link: 'See communities' },
    ],
    others: [
      { name: 'No ads', text: 'Nobody pays to stand higher in your feed, and no other company follows you here.', to: '/about/privacy', link: 'What we store' },
      { name: 'A way out', text: 'You can delete your account in Settings, without writing to anyone.' },
    ],
  },
  now: {
    name: 'Where we are now.',
    text: 'BINUS students can join today. We would like other campuses in Indonesia to follow, and we will say so here when one can. There is no date yet.',
  },
};
