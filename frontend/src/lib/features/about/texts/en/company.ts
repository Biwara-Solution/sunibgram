import type { CompanyText } from '#lib/features/about/texts/page.ts';

export const company: CompanyText = {
  title: 'Who makes Sunibgram: students in Jakarta, not BINUS University',
  description:
    'Sunibgram is made by a team of students in Jakarta. It is not an official product of BINUS University. Who we are, what we are not, and how to reach us.',
  heading: 'Made by students.',
  lead: 'Sunibgram is a student project from Jakarta. We build it, run it and answer the mail.',
  letter: {
    title: 'Hello,',
    text: [
      'We are a team of students, and we make a social network for campus students in Indonesia.',
      'We are not BINUS University. Sunibgram is not an official product, and the university does not sponsor it or work with us. We do not speak for it either.',
      'Sunibgram costs nothing. There are no ads and there is no paid plan. For now it is open to BINUS students, at all eight campuses.',
    ],
    from: 'The Sunibgram team, Jakarta',
  },
  contact: {
    title: 'Write to us.',
    rows: [
      { name: 'Questions and ideas', text: 'Choose Send feedback in the menu of the app, or write to us by email.', to: 'mailto:sunibgram@gmail.com', link: 'sunibgram@gmail.com' },
      { name: 'A security problem', text: 'Use the subject Security report, and give us time to fix it before you tell others.', to: 'mailto:sunibgram@gmail.com?subject=Security%20report', link: 'Send a security report' },
      { name: 'Something about you', text: 'To see, correct or delete your data, write from your BINUS email. We answer within 3 days.', to: '/about/privacy#your-controls', link: 'Your rights' },
      { name: 'A post or a person', text: 'Report it in the app. An admin reads it, and the person is not told who sent it.', to: '/about/help#safety', link: 'How to report' },
    ],
  },
};
