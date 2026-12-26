export const site = {
  menu: 'Menu',
  close: 'Close',
  back: 'Back',
  menuLabel: 'About Sunibgram',
  features: {
    name: 'Features',
    columns: [
      [
        {
          to: '/about/posts',
          name: 'Posts',
          links: [
            { to: '/about/posts#replies', name: 'Replies', text: 'Answers stay under the post.' },
            { to: '/about/posts#reposts', name: 'Reposts', text: 'With or without your words.' },
            { to: '/about/posts#polls', name: 'Polls', text: 'Two to four choices.' },
            { to: '/about/posts#24-hours', name: '24-hour posts', text: 'Gone from the feed a day later.' },
          ],
        },
      ],
      [
        {
          to: '/about/communities',
          name: 'Communities',
          links: [
            { to: '/about/communities#joining', name: 'Public or private', text: 'Open to all, or by request.' },
            { to: '/about/communities#finding', name: 'Finding one', text: 'Look through the categories.' },
            { to: '/about/communities#posts', name: 'Members only', text: 'What you write stays inside.' },
            { to: '/about/communities#admins', name: 'Tools for admins', text: 'Requests, rules and roles.' },
          ],
        },
      ],
      [
        {
          to: '/about/messages',
          name: 'Messages',
          links: [
            { to: '/about/messages#groups', name: 'Group chats', text: 'Up to 100 people in one chat.' },
            { to: '/about/messages#media', name: 'Voice notes', text: 'And photos, GIFs and videos.' },
          ],
        },
        {
          to: '/about/events',
          name: 'Events',
          links: [
            { to: '/about/events#official', name: 'Official events', text: 'An admin checked the papers.' },
            { to: '/about/events#your-own', name: 'Your own events', text: 'Any student can add one.' },
          ],
        },
      ],
      [
        {
          to: '/about/feeds',
          name: 'Feeds',
          links: [
            { to: '/about/feeds#faculty', name: 'My faculty', text: 'Only posts from your faculty.' },
            { to: '/about/feeds#own', name: 'Your own feed', text: 'Built from topics and people.' },
            { to: '/about/feeds#columns', name: 'Columns', text: 'Up to five feeds side by side.' },
            { to: '/about/feeds#saved', name: 'Saved posts', text: 'Sorted into collections.' },
          ],
        },
      ],
    ],
    pages: [
      { to: '/about/posts', name: 'Posts' },
      { to: '/about/communities', name: 'Communities' },
      { to: '/about/messages', name: 'Messages' },
      { to: '/about/events', name: 'Events' },
      { to: '/about/feeds', name: 'Feeds' },
    ],
    card: { to: '/about/news/24-hour-posts-columns-and-insights', title: '24-hour posts, columns and Insights.', link: 'See them in the app' },
  },
  groups: [
    {
      name: 'Resources',
      card: { to: '/about/algorithm', title: 'Ask a post why you see it, and it tells you.', link: 'How the feed works' },
      links: [
        { to: '/about/help', name: 'Help', text: 'Answers to common questions.' },
        { to: '/about/algorithm', name: 'How the feed works', text: 'What decides the order of For you.' },
        { to: '/about/privacy', name: 'Privacy', text: 'What we store, and for how long.' },
        { to: '/about/terms', name: 'Terms', text: 'The rules for using Sunibgram.' },
      ],
    },
    {
      name: 'Our story',
      card: { to: '/about/news', title: 'Version 2.0 brings Insights for your posts.', link: 'Open the changelog' },
      links: [
        { to: '/about/mission', name: 'Mission', text: 'What we want for campus.' },
        { to: '/about/story', name: 'Story', text: 'Why students started this.' },
        { to: '/about/use-cases', name: 'Use cases', text: 'A class, a club, a first week.' },
        { to: '/about/company', name: 'Company', text: 'Who we are, and who we are not.' },
      ],
    },
  ],
  news: 'Changelog',
  theme: 'Light or dark',
  join: 'Create account',
  login: 'Log in',
  openFeed: 'Open my feed',
  about: 'About',
  position: 'Sunibgram is social media for campus students in Indonesia. Now available for BINUS students.',
  madeBy: 'Built by students in Jakarta. Not an official BINUS product.',
  demo: {
    loading: 'Loading the demo',
    failed: 'The demo did not load. Load this page again to try once more.',
  },
  end: {
    title: 'Your campus email is your way in.',
    text: 'Three short forms, and your account is open.',
    write: 'Write to the team',
  },
};
