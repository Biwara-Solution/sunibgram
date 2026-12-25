import type { FeatureText } from '#lib/features/about/texts/page.ts';

export const feeds: FeatureText = {
  title: 'Feeds on Sunibgram: your faculty, your own feeds, columns and saved posts',
  description:
    'Read only your faculty, make a feed from topics and people, put up to five feeds side by side, and sort the posts you saved into collections.',
  heading: 'Read campus your way.',
  lead: 'For you puts posts in an order. Next to it are feeds that you control, and those show the newest first.',
  onPage: 'On this page',
  sections: [
    {
      id: 'faculty',
      tab: 'My faculty',
      scene: 'faculty',
      name: 'My faculty',
      text: 'Only posts from people who study in your faculty. Good for the question that only they can answer.',
      points: [
        'It is there from your first day, with nothing to set up',
        'Newest first',
        'The short name beside a username is their faculty',
      ],
      demo: 'The feed of one faculty is opened, and a post in it gets a like',
    },
    {
      id: 'own',
      tab: 'Your own',
      scene: 'ownFeed',
      name: 'Make your own',
      text: 'Give it a name, add words and people, and the feed fills with posts that match.',
      points: [
        'Up to five topics and 50 people in one feed',
        'Up to 20 feeds',
        'Make one public, and others can add it to theirs',
      ],
      demo: 'A feed for quiz week is made from one topic and one person, and set to public',
    },
    {
      id: 'columns',
      tab: 'Columns',
      scene: 'columns',
      name: 'Columns side by side',
      text: 'On a wide screen you can keep up to five open next to each other, such as For you, Following and Activity.',
      points: [
        'Each column scrolls by itself',
        'Move them left or right',
        'Your computer remembers them',
      ],
      demo: 'My faculty is added as a column and moved to the left',
    },
    {
      id: 'saved',
      tab: 'Saved',
      scene: 'saved',
      name: 'Save it for later',
      text: 'Press the bookmark, and the post is under Saved. Put it in a collection if you save a lot.',
      points: [
        'Up to 50 collections',
        'Nobody else sees what you saved',
        'One post can be in more than one collection',
      ],
      demo: 'A post is saved, put in a new collection, and found again there',
    },
  ],
  limits: {
    title: 'Which feed shows what.',
    rows: [
      { name: 'For you', text: 'Posts that you would probably answer, share or save come first.' },
      { name: 'Following', text: 'The people you follow, newest first.' },
      { name: 'My faculty', text: 'Your faculty, newest first.' },
      { name: 'Your own feeds', text: 'The topics and people you chose, newest first.' },
    ],
  },
};
