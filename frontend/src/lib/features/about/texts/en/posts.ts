import type { FeatureText } from '#lib/features/about/texts/page.ts';

export const posts: FeatureText = {
  title: 'Posts on Sunibgram: replies, quotes, polls and 24-hour posts',
  description:
    'Write up to 500 characters with photos, GIFs or a poll. Reply, repost and quote, post for 24 hours only, and see how often your posts were seen.',
  heading: 'Say it to campus.',
  lead: 'Write, reply, repost and ask. Every post shows the username and the faculty of who wrote it.',
  onPage: 'On this page',
  sections: [
    {
      id: 'replies',
      tab: 'Replies',
      scene: 'reply',
      name: 'Replies stay with the post',
      text: 'Answers stand under the post they belong to. Type @ and the first letters of a name to bring someone in.',
      points: [
        'Sort replies by Top or Recent',
        'Choose who can reply: anyone, people you follow, or people who follow you back',
        'Join up to ten posts into one thread',
      ],
      demo: 'A reply is written with a mention, sent, and another reply gets a like',
    },
    {
      id: 'reposts',
      tab: 'Reposts',
      scene: 'repost',
      name: 'Repost it, or add your own words',
      text: 'A repost passes a post on as it is. A quote puts it under your own words, with its author still on it.',
      points: [
        'Repost and Quote sit behind the same button',
        'Take a repost back with that button too',
        'Share sends a post to a chat, or copies its link',
      ],
      demo: 'A post is reposted, then quoted with a sentence of its own',
    },
    {
      id: 'polls',
      tab: 'Polls',
      scene: 'poll',
      name: 'Ask with a poll',
      text: 'Two to four choices, open for one hour up to seven days. You see the result once you have voted.',
      points: [
        'Choices can have a photo',
        'It closes by itself, and the result stays',
        'Polls are for posts to everyone, not for communities',
      ],
      demo: 'A vote in a poll shows the result, then a new poll with two choices is posted',
    },
    {
      id: '24-hours',
      tab: '24 hours',
      scene: 'day',
      name: 'Posts that last 24 hours',
      text: 'For a spare ticket or free cake. Press the clock in a new post, and it leaves the feed a day later.',
      points: [
        'Replies reach you as messages',
        'Only you see who liked it',
        'Afterwards it is in your archive, where only you can open it',
      ],
      demo: 'A new post is set to 24 hours and appears in the feed with the time it has left',
    },
    {
      id: 'insights',
      tab: 'Insights',
      scene: 'insights',
      name: 'See how your posts did',
      text: 'Insights counts how often your posts were seen, and where people found them. Nobody else can open yours.',
      points: [
        'The last 7, 30 or 90 days',
        'Replies, likes, reposts and new followers',
        'Each post has its own numbers too',
      ],
      demo: 'The page Insights, switched from 30 days to 7 and then to 90',
    },
  ],
  limits: {
    title: 'What fits in a post.',
    rows: [
      { name: 'Text', text: 'Up to 500 characters.' },
      { name: 'Photos and videos', text: 'Up to four in one post. GIFs count too.' },
      { name: 'Poll', text: 'Two to four choices, in place of photos.' },
      { name: 'The clock', text: 'Makes it a post that is gone after 24 hours.' },
      { name: 'Another post', text: 'Up to ten in a row become one thread.' },
      { name: 'Who can reply', text: 'Anyone, people you follow, or people who follow you back.' },
      { name: 'Drafts', text: 'Up to 50, kept in your browser without their photos.' },
      { name: 'Afterwards', text: 'You can edit, pin, archive or delete it.' },
    ],
  },
};
