import type { StoryText } from '#lib/features/about/texts/page.ts';

export const story: StoryText = {
  title: 'Our story: why students built Sunibgram',
  description:
    'A few BINUS students in Jakarta built the social app they wished they had on their first day. How Sunibgram began in April 2026, and what it has become.',
  heading: 'The app we wanted on our first day.',
  lead: 'Sunibgram is made by a few BINUS students in Jakarta. It is the social app they wished they had when they started.',
  begin: {
    title: 'How it began.',
    large:
      'Most social apps treat everyone the same, whether you share a lecture hall or live on the other side of the planet.',
    text: 'That works for the open internet. It does not work for a campus. We made something smaller. The people you see on Sunibgram are people you can meet.',
  },
  soFar: {
    title: 'So far.',
    rows: [
      { name: 'April 2026', text: 'The first lines of code.' },
      { name: 'May 2026', text: 'A private test. Posts work first, then messages, communities and events.' },
      { name: 'June 2026', text: 'The beta opens to every BINUS student.', to: '/about/news/sunibgram-enters-beta', link: 'Read about that day' },
      { name: 'December 2026', text: 'A new look, 24-hour posts, columns and Insights.', to: '/about/news', link: 'Open the changelog' },
    ],
  },
  values: {
    title: 'What we keep coming back to.',
    rows: [
      { name: 'Email first', text: 'We would rather grow slower than open the door to accounts that nobody can place.' },
      { name: 'Small is fine', text: 'A feed the size of a campus has fewer posts, and more of them are about your week.' },
      { name: 'On our own', text: 'We are not a part of BINUS University. That keeps decisions close to the students who use the app.' },
    ],
  },
};
