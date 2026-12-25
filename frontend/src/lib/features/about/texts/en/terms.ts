import type { ReadingText } from '#lib/features/about/texts/page.ts';

export const terms: ReadingText = {
  title: 'The rules for using Sunibgram',
  description:
    'Who can have an account, what you may post, who owns it, how reports work and what happens when someone breaks the rules of Sunibgram.',
  heading: 'Terms',
  lead: 'The rules for using Sunibgram, and what you can expect from us.',
  onPage: 'On this page',
  changed: 'Last changed December 2026',
  short: {
    title: 'In short',
    points: [
      'One account for each BINUS student, with your own @binus.ac.id email.',
      'What you post stays yours. Post only what you have the right to share.',
      'No harassment, no exam leaks, no spam. An admin reads every report.',
      'We are students, not a big company. Keep your own copy of what matters.',
    ],
  },
  parts: [
    {
      id: 'acceptance',
      name: 'Acceptance of these terms',
      text: [
        'By creating an account or using Sunibgram, you agree to be bound by these terms. If you do not agree, please do not create an account or use the service.',
        'Sunibgram is operated by a team of students, independently of BINUS University. Throughout this document, "we", "us", and "Sunibgram" refer to that team.',
      ],
    },
    {
      id: 'eligibility',
      name: 'Who can use Sunibgram',
      text: [
        'Sunibgram is open only to BINUS students. To create an account you must:',
        [
          'Have a valid @binus.ac.id email address and complete verification by email.',
          'Provide accurate information for your profile, including your faculty.',
          'Hold no more than one Sunibgram account at a time.',
          'Ask a parent or guardian to agree first if you are under 18.',
        ],
        'We may close an account when we have a good reason to believe that these points are not true for it.',
      ],
    },
    {
      id: 'your-account',
      name: 'Your account',
      text: [
        "You are responsible for what happens under your account. Keep your password private, and don't share login details. If you suspect someone else has accessed your account, change your password and let us know.",
        'You can edit your profile, change your password and delete your account at any time in Settings. A deleted account is hidden at once and gone for good after 30 days. Logging in during those days keeps it. The [Privacy page](/about/privacy#retention) says what is deleted.',
      ],
    },
    {
      id: 'your-content',
      name: 'Your content',
      text: [
        'You keep ownership of the posts, replies, messages, files, images, polls, and other content you post on Sunibgram (your Content).',
        'By posting Content, you grant Sunibgram a non-exclusive, royalty-free licence to host, display, and distribute it on the service, only as necessary to show it to the people you intended (your followers, the community you posted in, the people you sent it to, etc.). This ends when you delete the Content or your account.',
        'You confirm that you have the right to post your Content. For example, that you own the media you upload or have permission to share it.',
      ],
    },
    {
      id: 'acceptable-use',
      name: 'Acceptable use',
      text: [
        'To keep Sunibgram useful and safe for campus, you agree not to:',
        [
          'Harass, threaten, dox, or impersonate other students.',
          'Post content that is illegal, sexually explicit, violent, or designed to incite hate.',
          'Share academic dishonesty material (exam leaks, paid assignment services, etc.).',
          'Spam, scrape, or otherwise automate the service without our written permission.',
          'Circumvent moderation actions, blocks, bans, or rate limits.',
          'Attempt to break into, probe, or stress-test the service outside our security-report process.',
          "Use Sunibgram for commercial promotion that isn't clearly a campus event or community.",
        ],
        'We may remove Content that breaks these rules, and close the account behind it.',
      ],
    },
    {
      id: 'communities',
      name: 'Communities and moderation',
      text: [
        'Communities are run by their admins. They write its rules and keep them, and can remove or ban members.',
        'We may step in if a community is being used to break these terms, but day-to-day moderation is a community-level responsibility.',
      ],
    },
    {
      id: 'reports',
      name: 'Reports and enforcement',
      text: [
        'Anyone with an account can report a post or a profile they believe breaks the rules. An admin reads every report. The person is not told who sent it.',
        'When we remove a post, its author gets the reason in Activity. For serious or repeated cases we close the account. If you think we were wrong, write to [sunibgram@gmail.com](mailto:sunibgram@gmail.com).',
      ],
    },
    {
      id: 'intellectual-property',
      name: 'Sunibgram intellectual property',
      text: [
        'The Sunibgram name, logo, and the software that powers the service belong to the Sunibgram team. You may not copy the source code, scrape branding, or present yourself as Sunibgram without our written permission.',
      ],
    },
    {
      id: 'termination',
      name: 'Termination',
      text: [
        "You can delete your account in Settings at any time. We can close your account if you break these terms, if your eligibility changes (for example, you are no longer a BINUS student), or if we're required to do so by law.",
      ],
    },
    {
      id: 'disclaimer',
      name: 'Disclaimer of warranties',
      text: [
        "Sunibgram is provided as is and as available. We do our best to keep it running, but we don't promise it will be free of bugs, outages, or data loss. Always keep your own copies of anything important.",
        "Sunibgram is a student project. While we take security and reliability seriously, we are not an enterprise vendor and don't offer service-level guarantees.",
      ],
    },
    {
      id: 'liability',
      name: 'Limitation of liability',
      text: [
        'To the extent permitted by applicable law, Sunibgram and its team are not liable for indirect, incidental, or consequential damages arising from your use of the service. Nothing in these terms takes away a right that the law gives you.',
      ],
    },
    {
      id: 'changes',
      name: 'Changes to these terms',
      text: [
        'We may update these terms when the service changes. The date above always reflects the most recent revision. When a change matters for you, we email you before it counts. If you do not agree with it, you can delete your account before then. Using Sunibgram after that means you accept the new terms.',
      ],
    },
    {
      id: 'governing-law',
      name: 'Governing law',
      text: [
        "These terms are governed by the laws of the Republic of Indonesia. Any dispute that we can't resolve informally will be handled in the courts of Jakarta.",
      ],
    },
    {
      id: 'contact',
      name: 'Contact',
      text: [
        'Questions about these terms? Write to [sunibgram@gmail.com](mailto:sunibgram@gmail.com).',
      ],
    },
  ],
};
