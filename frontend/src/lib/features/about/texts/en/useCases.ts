import type { UseCasesText } from '#lib/features/about/texts/page.ts';

export const useCases: UseCasesText = {
  title: 'How students use Sunibgram: first week, class, club and events',
  description:
    'Your first week on campus, a group project, a club, an event or exam week. What you can do with Sunibgram in each, and where to find it in the app.',
  heading: 'Five weeks on campus.',
  lead: 'What the same app is good for in your first week, in a group project, and when the quiz is tomorrow.',
  choose: 'Which week is yours?',
  weeks: [
    { name: 'The first week', text: 'You know nobody yet. Open My faculty, read what people ask, and answer one thing you know.', to: '/about/feeds#faculty', link: 'My faculty', scene: 'faculty', demo: 'The feed of one faculty is opened, and a post in it gets a like' },
    { name: 'The group project', text: 'Start a group for the four of you. Send the photo of the whiteboard before it is wiped.', to: '/about/messages#groups', link: 'Group chats', scene: 'groups', demo: 'A group is made with two people, and both answer' },
    { name: 'The club', text: 'Give it a community with its own rules. New people ask to join, and you pin what they should read.', to: '/about/communities#admins', link: 'Tools for admins', scene: 'admins', demo: 'An admin accepts two requests and pins a post' },
    { name: 'The event', text: 'Put it on the calendar, invite people, and answer their questions in one place.', to: '/about/events#your-own', link: 'Your own events', scene: 'ownEvent', demo: 'An event for board games is made, and two people are invited' },
    { name: 'The exams', text: 'Make a feed for the subject, and save the good answers into a collection.', to: '/about/feeds#own', link: 'Your own feed', scene: 'ownFeed', demo: 'A feed for quiz week is made from one topic and one person, and set to public' },
  ],
};
