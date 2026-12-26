import type { FeatureText } from '#lib/features/about/texts/page.ts';

export const messages: FeatureText = {
  title: 'Messages on Sunibgram: private chats, groups and voice notes',
  description:
    'Write to one person or a group of up to 100. Send photos, videos, GIFs and voice notes, reply to one message, react to it, and edit or delete your own.',
  heading: 'Talk it over in private.',
  lead: 'Ask about the poster on the notice board, plan the group project, find out who has the notes.',
  onPage: 'On this page',
  sections: [
    {
      id: 'one-to-one',
      tab: 'One to one',
      scene: 'messages',
      name: 'One to one',
      text: 'Open a profile and write. You see when the other person is typing, and how far they have read.',
      points: [
        'Up to 5,000 characters in one message',
        'Reply to a single message, so nobody has to guess',
        'Block someone, and neither of you can write to the other',
      ],
      demo: 'A message is sent, the other person types and answers',
    },
    {
      id: 'groups',
      tab: 'Groups',
      scene: 'groups',
      name: 'Groups of up to 100',
      text: 'Choose the people, give it a name and start. Members can bring in others.',
      points: [
        'The person who made the group can remove members',
        'Mute a group that talks too much',
        'Leave without asking anyone',
      ],
      demo: 'A group is made with two people, and both answer',
    },
    {
      id: 'media',
      tab: 'Media',
      scene: 'media',
      name: 'Photos, GIFs and voice notes',
      text: 'Send up to four photos or videos at once, a GIF, or a voice note when typing takes too long.',
      points: [
        'Voice notes play inside the chat',
        'A post you share opens from the message',
        'Files open only through a link that expires',
      ],
      demo: 'A picture of a ticket and a voice note arrive, and the voice note is played',
    },
    {
      id: 'changes',
      tab: 'Changes',
      scene: 'changes',
      name: 'Change your mind',
      text: 'Wrong time, wrong group, wrong joke. Edit a message, or delete it for everyone.',
      points: [
        'An edited message says that it was edited',
        'A deleted one leaves a short note in its place',
        'A reaction takes one press, and one more takes it back',
      ],
      demo: 'A message gets a reaction, one is edited, and another is deleted for everyone',
    },
  ],
  limits: {
    title: 'Who can read this.',
    rows: [
      { name: 'You and them', text: 'Only the people in the conversation see it in the app.' },
      { name: 'In our database', text: 'The text is encrypted there. We hold the key, so it is not end-to-end encryption.' },
      { name: 'Admins', text: 'There is no page where an admin can read messages.' },
      { name: 'The feed', text: 'For you never uses what you write in messages.' },
      { name: 'Passwords', text: 'Do not send them here, or in any other chat.' },
    ],
  },
};
