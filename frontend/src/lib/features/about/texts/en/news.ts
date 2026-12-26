import type { Article } from '#lib/features/about/texts/page.ts';
import { versions } from './versions.ts';

export const news = {
  title: 'Sunibgram changelog: what is new in every version',
  description: 'Every version of Sunibgram with its date: what is new, what works better, what was fixed and what was removed.',
  heading: 'Changelog',
  lead: 'What changed in Sunibgram, and when.',
  all: 'All versions',
  test: 'Private test',
  read: 'See it in the app',
  back: 'Back to the changelog',
  kinds: { added: 'New', better: 'Better', fixed: 'Fixed', removed: 'Removed' },
  versions,
  /** With the demos. */
  articles: [
    {
      slug: '24-hour-posts-columns-and-insights',
      date: '2026-12-25',
      title: '24-hour posts, columns and Insights',
      description: 'What came to Sunibgram since the beta, and where you find it.',
      parts: [
        {
          name: 'Posts that leave after a day',
          text: [
            'Press the clock in a new post, and it is gone 24 hours later. Replies reach you as messages, and only you see who liked it. Afterwards it is in your archive.',
            'You can now also write up to ten posts at once, and they become one thread. And the archive takes a post off your profile without deleting it. Restore puts it back with its likes and replies.',
          ],
          scene: 'day',
          demo: 'A new post is set to 24 hours and appears in the feed with the time it has left',
        },
        {
          name: 'Feeds side by side',
          text: [
            'On a wide screen, open Feed options at the top of Home and choose Open columns. Up to five fit, such as For you, Following and Activity.',
            'You can also make a feed of your own from topics and people. Make it public, and others can add it to theirs.',
          ],
          scene: 'columns',
          demo: 'My faculty is added as a column and moved to the left',
        },
        {
          name: 'Your numbers',
          text: [
            'Insights shows how often your posts were seen and where, for the last 7, 30 or 90 days. It is on your profile, and only you can open it.',
          ],
          scene: 'insights',
          demo: 'The page Insights, switched from 30 days to 7 and then to 90',
        },
        {
          name: 'And a new look',
          text: ['The whole app was drawn again, in light and dark. Do you miss something? Choose Send feedback in the menu.'],
        },
      ],
    },
    {
      slug: 'sunibgram-enters-beta',
      date: '2026-06-03',
      title: 'Sunibgram is open to every BINUS student',
      description: 'The beta starts today. This is what works, and how to join.',
      parts: [
        {
          name: 'The door is open',
          text: [
            'Today we open Sunibgram to everyone with an @binus.ac.id email. It was a private test until now. From today anyone on campus can sign in, set up a profile and post.',
          ],
        },
        {
          name: 'What works now',
          text: [
            [
              'Joining with your BINUS email and a code.',
              'Posts: write, reply, like, save and repost.',
              'Profiles with a photo and a bio, and following each other.',
              'Communities for your club, study group or interest, with rules, roles and join requests.',
              'A feed of your own faculty.',
              'Messages, one to one and in groups, with photos, GIFs and voice notes.',
              'Events, with a check by an admin for the official ones.',
              'Search, mentions, private accounts and Activity that arrives at once.',
            ],
          ],
        },
        {
          name: 'How to join',
          text: [
            '[Create an account](/signup) with your BINUS email and the code we send. There is no waiting list, and you need no invitation.',
            'Is something broken, or do you have an idea? Choose Send feedback in the menu.',
          ],
        },
      ],
    },
  ] as Article[],
};
