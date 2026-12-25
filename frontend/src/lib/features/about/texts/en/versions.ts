import type { Version } from '#lib/features/about/texts/page.ts';

/** The newest first. */
export const versions: Version[] = [
  {
    number: '2.0.0',
    date: '2026-12-25',
    title: 'A new look, and posts that leave after a day',
    text: 'We built the whole app again since the beta. The list is long, so it is sorted by the parts of the app.',
    slug: '24-hour-posts-columns-and-insights',
    changes: [
      {
        kind: 'added',
        parts: [
          {
            name: 'Posts',
            lines: [
              'Set a post to 24 hours, and it leaves the feed a day later. Replies reach you as messages, and only you see who liked it.',
              'Quote a post: it stands below your own words, with its author still on it.',
              'Write up to ten posts at once. They become one thread.',
              'Leave a post half finished. Up to 50 drafts wait in your browser.',
              'Pin one post to the top of your profile.',
              'Archive a post to take it off your profile. Restore puts it back with its likes and replies.',
              'Let old posts go to the archive by themselves, after 30 days, 90 days or a year.',
              'See who liked, reposted or quoted a post.',
              'Change who can reply, also after you have posted.',
            ],
          },
          {
            name: 'Feeds',
            lines: [
              'Make a feed from up to five topics and 50 people. You can have 20 of them.',
              'Make a feed public, and others can add it to theirs.',
              'Put up to five feeds side by side on a wide screen, and move them left or right.',
            ],
          },
          {
            name: 'Insights',
            lines: [
              'See how often your posts were seen in the last 7, 30 or 90 days.',
              'See where people found them, such as For you, Search or your profile.',
              'Open the numbers of a single post.',
            ],
          },
          {
            name: 'Communities and events',
            lines: [
              'A community can hold its own events, with invited members, reactions and comments.',
              'Admins can take out a post, or ban someone with a reason.',
              'Choose which campuses an event is for, and look at one campus at a time.',
              'A reminder in Activity one day before an event that you joined.',
            ],
          },
          {
            name: 'Your account',
            lines: [
              'With a private account, you accept or decline everyone who wants to follow you.',
              'The theme can follow your device.',
              'Delete your account in Settings. It is hidden at once and gone after 30 days. Until then you can come back.',
            ],
          },
        ],
      },
      {
        kind: 'better',
        parts: [
          {
            name: 'Reading',
            lines: [
              'Every screen was drawn again for phone, tablet and computer, in light and dark.',
              'For you learns from replies, follows and what you already saw.',
              'Why you see this explains how a post came into For you.',
              'Back takes you to the exact place in a list.',
              'The feed goes on with older posts when you have read all the new ones.',
              'Photos load in the size of your screen.',
            ],
          },
          {
            name: 'Search and Activity',
            lines: [
              'Search has filters for the faculty, the person and the time.',
              'Search starts with the topics people write about now.',
              'Activity has filters, and puts the likes of one post together.',
            ],
          },
          {
            name: 'Messages',
            lines: [
              'Messages has its own number for what you have not read.',
              'Long conversations load in parts.',
              'A message that was not sent stays there, and you can send it again.',
            ],
          },
          {
            name: 'When something goes wrong',
            lines: [
              'A page that did not load says so and offers Try again.',
              'One line tells you when there is no internet.',
              'The app asks before a private community becomes public.',
            ],
          },
        ],
      },
      {
        kind: 'fixed',
        parts: [
          {
            lines: [
              'You stay logged in after the first hour.',
              'After logging in, you come back to the link that you opened.',
              'A new password logs out your other devices.',
              'Private and blocked posts no longer show behind a repost.',
              'A post or message that is sent again after a lost connection is not made twice.',
              'The numbers of likes, replies and reposts stay right.',
              'The photos of a post keep their order.',
              'A line break counts as one character of the 500.',
              'Videos no longer keep the place where they were taken.',
              'Event times follow the clock of the campus.',
              'A community always keeps at least one admin.',
              'An email with a code is sent again when the first try fails.',
              'A window no longer makes the page disappear for a moment.',
            ],
          },
        ],
      },
      {
        kind: 'removed',
        parts: [
          {
            lines: [
              'Fox, the AI assistant, and its summaries of threads.',
              'The paid plan. Everything in the app is free.',
              'The leaderboard.',
            ],
          },
        ],
      },
    ],
  },
  {
    number: '1.0.0',
    date: '2026-06-03',
    title: 'Open to every BINUS student',
    text: 'The private test ended. From this day, nobody needed an invitation.',
    slug: 'sunibgram-enters-beta',
    changes: [
      {
        kind: 'added',
        parts: [
          {
            lines: [
              'The beta: anyone with an @binus.ac.id email can join.',
              'New students follow a few people first, so their feed is not empty.',
              'These pages about Sunibgram.',
              'About this account shows when someone joined, and whether they changed their username.',
              'Press a profile picture to see it large.',
              'Up to four photos with your feedback.',
              'Fox, an AI assistant that answered questions and summed up long threads. It left again in 2.0.0.',
            ],
          },
        ],
      },
      {
        kind: 'better',
        parts: [
          {
            lines: [
              'The app fits on the screen of a phone, with a bar at the bottom for the main pages.',
              'A clearer form to sign up.',
              'Privacy and Terms were written again.',
            ],
          },
        ],
      },
    ],
  },
  {
    number: '0.5.0',
    date: '2026-05-30',
    title: 'Light theme, block and mute',
    text: 'The biggest version of the private test. It added Settings, and more ways to keep people at a distance.',
    isTest: true,
    changes: [
      {
        kind: 'added',
        parts: [
          {
            name: 'Settings',
            lines: [
              'A light theme beside the dark one.',
              'Private accounts: only your followers see your posts.',
              'Block someone, and they cannot see your posts, follow you or write to you.',
              'Mute someone, and their posts are gone from your feed. They are not told.',
              'Change your password with a code from your email.',
            ],
          },
          {
            name: 'Posts',
            lines: [
              'Mention someone with @.',
              'Share a post to a chat, or copy its link.',
              'Collections for the posts you saved.',
              'Repost a post that has a poll.',
            ],
          },
          {
            name: 'Around the app',
            lines: [
              'People to follow beside the feed.',
              'Read the document of an official event without a download.',
              'Send feedback: report a fault, or ask for something new.',
              'A leaderboard. It left again in 2.0.0.',
            ],
          },
        ],
      },
      {
        kind: 'better',
        parts: [
          {
            lines: [
              'Several replies by one person stand together as a thread.',
              'Crop the picture of an event before you save it.',
              'The app asks before you delete an event.',
            ],
          },
        ],
      },
    ],
  },
  {
    number: '0.4.0',
    date: '2026-05-26',
    title: 'Activity, and reports',
    text: 'Until this version, you had to look for yourself whether anyone had answered.',
    isTest: true,
    changes: [
      {
        kind: 'added',
        parts: [
          {
            lines: [
              'Activity tells you about likes, replies, reposts and new followers.',
              'Report a post that breaks the rules.',
              'Pages with the followers of a person, and with who they follow.',
              'The faculty beside the name.',
              'Popular hashtags and events beside the feed.',
              'Posts inside an event, for questions and answers.',
              'A list of only the events that you joined.',
              'Change or delete your own event.',
            ],
          },
        ],
      },
      {
        kind: 'better',
        parts: [
          {
            lines: [
              'The feed and the replies load more while you scroll.',
              'The app asks before you delete a post.',
              'The buttons below a post are larger.',
            ],
          },
        ],
      },
      { kind: 'fixed', parts: [{ lines: ['Several faults in reposts and polls.', 'You are no longer logged out without a reason.'] }] },
    ],
  },
  {
    number: '0.3.0',
    date: '2026-05-22',
    title: 'Polls, and a say in who replies',
    text: 'This one was about posts, and about who gets to answer them.',
    isTest: true,
    changes: [
      {
        kind: 'added',
        parts: [
          {
            lines: [
              'Polls with two to four choices. You set how long they are open.',
              'Choose who can reply to a post.',
              'A feed of your own faculty, and one of your communities.',
              'Rules for a community, on its page About.',
            ],
          },
        ],
      },
      { kind: 'better', parts: [{ lines: ['A new order of posts in For you.', 'All replies of a post on one page.'] }] },
    ],
  },
  {
    number: '0.2.0',
    date: '2026-05-19',
    title: 'Messages, communities and events',
    text: 'The version that made it more than a feed.',
    isTest: true,
    changes: [
      {
        kind: 'added',
        parts: [
          {
            name: 'Messages',
            lines: [
              'Chats with one person or a group.',
              'Photos, videos, GIFs and voice notes.',
              'Reply to one message, and edit or delete your own.',
              'See when someone is typing, and whether they have read it.',
            ],
          },
          {
            name: 'Communities',
            lines: [
              'Start one, choose a category, and make it public or private.',
              'Accept or decline who wants to join a private one.',
              'Give members a role, or remove them.',
            ],
          },
          {
            name: 'Events',
            lines: [
              'Add an event with a place, a start and an end.',
              'Official events with a document that an admin checks.',
            ],
          },
        ],
      },
      { kind: 'better', parts: [{ lines: ['The text of messages is encrypted in our database.'] }] },
    ],
  },
  {
    number: '0.1.0',
    date: '2026-05-12',
    title: 'The first version that worked',
    text: 'Fifteen days after the first line of code, a few of us could log in and post.',
    isTest: true,
    changes: [
      {
        kind: 'added',
        parts: [
          {
            lines: [
              'Accounts with a BINUS email and a code. A code also gets you back in when you forget your password.',
              'Posts with photos, which you can edit and delete.',
              'Replies, likes, saves and reposts.',
              'Profiles with a picture, a banner and a bio of up to 160 characters.',
              'Follow each other, with a feed of only the people you follow.',
              'Search for people, posts and communities.',
            ],
          },
        ],
      },
    ],
  },
];
