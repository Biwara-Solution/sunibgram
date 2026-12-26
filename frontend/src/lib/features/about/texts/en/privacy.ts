import type { ReadingText } from '#lib/features/about/texts/page.ts';

// Keep it true: docs/GOING_LIVE.md, step 5, lists what these promises ask from the people who run the site.
export const privacy: ReadingText = {
  title: 'What Sunibgram keeps about you, and who sees it',
  description:
    'What Sunibgram keeps about you, what it is used for, who sees it, where it is stored and for how long. Under the Indonesian law on personal data.',
  heading: 'Privacy',
  lead: 'What we keep about you, why, and for how long.',
  onPage: 'On this page',
  changed: 'Last changed December 2026',
  short: {
    title: 'In short',
    points: [
      'No ads, no trackers of other companies, and we do not sell your data.',
      'Messages are encrypted in our database, but we hold the key. For you never uses them.',
      'The author of a post sees how often it was seen, never who saw it.',
      'Delete your account, and nobody can see it. After 30 days it is gone.',
    ],
  },
  parts: [
    {
      id: 'who-we-are',
      name: 'Who we are',
      text: [
        'Sunibgram is a campus social network made by students. It is not part of BINUS University. This page says what we do with information about you, under the Indonesian law on personal data (Law No. 27 of 2022). It counts for everyone with an account and everyone who writes to us.',
      ],
    },
    {
      id: 'what-we-collect',
      name: 'What we keep',
      text: [
        [
          '**Your account**: BINUS email, name, username, faculty, campus and password. The password is stored as a one-way hash, so we cannot read it.',
          '**What you add to your profile**: photo and bio. Birthday and gender only if you fill them in. Only you see those two, and we use them for nothing else.',
          '**What you make**: posts, replies, polls, events, communities, messages, photos and other files.',
          '**What you do**: likes, saves, reposts, votes, follows, blocks, mutes, the communities and events you join, and your own feeds.',
          '**When you read a conversation.** The others in it can see how far you read.',
          '**Changes to your profile**: your old and new name, username and campus, with the date.',
          '**Posts you saw.** Which posts were on your screen, how often and for how many seconds, and whether you opened the profile of the author from there or followed them. The author sees only totals and where people saw the post, never your name.',
          '**Posts you marked Not interested.**',
          '**Reports and feedback** you send us.',
          '**Errors in the website.** When a page breaks while you are logged in, it sends us the error, the address of the page and the name of your browser.',
          '**Your IP address.** We use it for up to a day to stop too many tries. It is also in the email that tells you about a new login, with the name of your browser. Our server log keeps it in a few cases, for example when somebody deletes an event or an admin decides something.',
        ],
        'One cookie keeps you logged in. We do not ask for your contacts or your location, and we do not follow you on other sites.',
      ],
    },
    {
      id: 'how-we-use-it',
      name: 'Why we may use it',
      text: [
        [
          '**To give you the service you signed up for**: showing your posts to the right people, sending your messages, checking that you are a BINUS student, and emailing you codes and warnings about your account.',
          '**Because you agreed**: your birthday, gender, photo and bio. You can take that back at any time.',
          '**Because we need it to run a safe and useful app**: choosing the order of the posts in For you, counting views, stopping spam and abuse, and answering reports.',
          '**Because a law tells us to.**',
        ],
        'For you uses your likes, saves, replies, reposts and follows, your faculty, campus and communities, and the posts you saw or hid. It never uses your messages. You can read [how the feed works](/about/algorithm), or use Following, which shows the newest posts first.',
        'We do not sell your data. There are no advertisements and no trackers of other companies on Sunibgram.',
      ],
    },
    {
      id: 'who-sees-what',
      name: 'Who sees what',
      text: [
        [
          '**Public posts** and posts in a public community: everyone with an account.',
          '**Posts in a private community**: only its members.',
          '**A private account**: only people you approve see your posts. Your name, username, photo, bio, faculty, campus and number of followers stay visible to everyone with an account.',
          '**Messages**: the people in the conversation.',
          '**Documents of an official event**: everyone who can open the event.',
          '**24-hour posts**: only you see who liked them, and replies reach you as a message.',
          '**Admins of Sunibgram**: your name and email in the list of accounts, reported posts and profiles, and feedback. There is no page where they can read messages.',
        ],
      ],
    },
    {
      id: 'where',
      name: 'Where your data is',
      text: [
        [
          '**Photos, videos and documents** are stored by Tencent Cloud in Jakarta.',
          '**Everything else** is in our own database, on a server that we rent from a hosting company.',
          '**Emails** that we send you, and that you send us, go through Google. They can be stored outside Indonesia.',
          '**GIFs** in posts and messages come from KLIPY. When you search for one, our server passes on the words, without your name or IP address. The pictures load from KLIPY itself, so KLIPY receives your IP address when you look at them.',
        ],
        'We give these companies only what they need for this. We give data to an authority only when a law asks for it.',
      ],
    },
    {
      id: 'security',
      name: 'How we protect it',
      text: [
        'The text of messages is encrypted in our database. We hold the key, so this is not end-to-end encryption. Files in messages open only with a link that expires. Anyone who has the link to a photo in a post or a profile can open it.',
        'If personal data leaks, we tell the people it is about and the authority within 3 days: which data, when and how it happened, and what we did.',
        'Did you find a security problem? Write to [sunibgram@gmail.com](mailto:sunibgram@gmail.com) with the subject Security report, and give us time to fix it before you tell others.',
      ],
    },
    {
      id: 'retention',
      name: 'How long we keep it',
      text: [
        [
          '**Your account and what you make**: until you delete it.',
          '**Posts you saw**: 30 days after you last saw the post. The totals stay without your name.',
          '**Codes by email**: they work for 10 minutes, and we delete them a week later.',
          '**The server log**: a fixed size. The oldest lines go when it is full.',
        ],
        '**When you delete your account**, nobody can see it from that moment. After 30 days we delete it with your posts, messages, photos and files, and we email you that it is done. Logging in during those 30 days keeps the account. What stays: replies that others wrote to you, communities that have other members, and reports about you or written by you, without the link to your account.',
      ],
    },
    {
      id: 'your-controls',
      name: 'Your rights',
      text: [
        [
          '**See and correct** your profile in Edit profile and in Settings.',
          '**Get a copy** of your data in a file that a computer can read.',
          '**Take back your agreement** for your birthday or gender. We remove them.',
          '**Limit or object** to what we do with your data, for example the order of posts in For you.',
          '**Delete** a post, unsend a message, or delete your account in Settings, under Account.',
          '**Complain** to the authority for personal data, or go to court, when you think we break the law.',
        ],
        'For anything that has no button, write to [sunibgram@gmail.com](mailto:sunibgram@gmail.com) from your BINUS email. We answer within 3 days. Also write to us when you do not want to wait the 30 days after deleting your account.',
      ],
    },
    {
      id: 'age',
      name: 'If you are under 18',
      text: [
        'Ask a parent or guardian to agree before you create an account. They can write to us to see or delete your data.',
      ],
    },
    {
      id: 'changes',
      name: 'When this page changes',
      text: [
        'We change the date at the top. When a change matters for you, we email you before it counts.',
      ],
    },
  ],
};
