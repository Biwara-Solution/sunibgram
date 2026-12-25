import type { HelpText } from '#lib/features/about/texts/page.ts';

export const help: HelpText = {
  title: 'Help with Sunibgram: joining, your account, posts and events',
  description:
    'The code did not arrive, a forgotten password, private accounts, polls, columns, communities, reports and deleting your account. Short answers.',
  heading: 'What do you need help with?',
  lead: 'Is your question not here? Write to [sunibgram@gmail.com](mailto:sunibgram@gmail.com).',
  onPage: 'Topics',
  search: 'Search the answers',
  found: {
    one: '1 answer for “{words}”',
    many: '{count} answers for “{words}”',
    none: 'No answer for “{words}”. Try one word, or write to us.',
  },
  parts: [
    {
      id: 'joining',
      name: 'Joining',
      questions: [
        {
          name: 'Who can join?',
          text: 'For now, everyone with an @binus.ac.id email. You get a code by email to show that the address is yours.',
        },
        {
          name: 'The code did not arrive',
          text: 'Look in Junk first. A code works for 10 minutes, and you can ask for a new one on the same screen. After three codes, wait 10 minutes.',
        },
        {
          name: 'I forgot my password',
          text: '[Reset it](/forgot-password) with a code that we send to your BINUS email.',
        },
        {
          name: 'Do I have to install something?',
          text: 'No. Sunibgram runs in the browser of your phone or computer.',
        },
        {
          name: 'Are the people in the demos real?',
          text: 'No. The demos on these pages are the app itself, but the people, clubs and numbers in them are samples.',
        },
      ],
    },
    {
      id: 'account',
      name: 'Your account',
      questions: [
        {
          name: 'Can I change my name, username or faculty?',
          text: 'Your name and username, yes. Open Edit profile. It also says when you can change them again. The faculty stays as you chose it when you joined. Write to us if it is wrong.',
        },
        {
          name: 'How do I make my account private?',
          text: 'In Settings, under Privacy. Then only the followers you accept see your posts. The people who follow you now stay.',
        },
        {
          name: 'Can I delete my account?',
          text: 'Yes, in Settings, under Account. Nobody can see your account from then on, and after 30 days it is deleted for good. Log in before that to keep it.',
        },
      ],
    },
    {
      id: 'posts',
      name: 'Posts and feeds',
      questions: [
        {
          name: 'What is a 24-hour post?',
          text: 'A post that is gone a day later. Press the clock in the window for a new post. Replies come to you as a message, and only you see who liked it. You find it in your archive afterwards.',
        },
        {
          name: 'How does a poll work?',
          text: 'You give two to four choices and say how long it stays open, from one hour to seven days. Everyone sees the result after they vote, or when it closes. A post in a community cannot have a poll.',
        },
        {
          name: 'Can I make my own feed?',
          text: 'Yes. Press the plus next to your feeds, and choose up to five topics and 50 people. A public feed can be added by others.',
        },
        {
          name: 'What are columns?',
          text: 'Up to five feeds side by side, for example For you, Following and Activity. On a wide screen, press Feed options at the top of Home and choose Open columns.',
        },
        {
          name: 'Where are the posts I saved?',
          text: 'Under Saved in the menu. Hold the bookmark of a post to put it in a collection. You can make up to 50 collections, and nobody else sees them.',
        },
        {
          name: 'Who saw my posts?',
          text: 'Insights on your profile shows how often your posts were seen and where, for the last 7, 30 or 90 days. You see numbers, not names, and nobody else sees them.',
        },
        {
          name: 'Why do I see this post?',
          text: 'Open the menu of the post and choose Why you see this. [How the feed works](/about/algorithm) explains the rest.',
        },
      ],
    },
    {
      id: 'communities',
      name: 'Communities and events',
      questions: [
        {
          name: 'What is the difference between a public and a private community?',
          text: 'Everyone can read and join a public community. A private one asks its admins first, and only members read the posts.',
        },
        {
          name: 'Why is an event official?',
          text: 'Its organiser sent a document, and an admin checked it. Every student can also put an unofficial event on the calendar. Nobody checks those first.',
        },
      ],
    },
    {
      id: 'safety',
      name: 'Safety',
      questions: [
        {
          name: 'How do I report something?',
          text: 'Open the menu of the post or the profile and choose Report. An admin reads it. The person is not told who sent it.',
        },
        {
          name: 'Who can read my messages?',
          text: 'The people in the conversation. The text is encrypted in our database, but we hold the key, so it is not end-to-end encryption. Admins have no page to read messages.',
        },
      ],
    },
  ],
};
