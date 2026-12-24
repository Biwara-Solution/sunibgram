import type { Metadata } from 'next';
import Link from 'next/link';

export const metadata: Metadata = {
  title: 'Privacy',
  description: 'What Sunibgram keeps about you, what it is used for, and who sees it.',
};

const Mail = () => <a href="mailto:sunibgram@gmail.com">sunibgram@gmail.com</a>;

/** Keep it true: docs/GOING_LIVE.md, step 5, lists what these promises ask from the people who run the site. */
export default function PrivacyPage() {
  return (
    <>
      <h1>Privacy</h1>
      <time dateTime="2026-12">Last changed December 2026</time>

      <h2 id="who-we-are">Who we are</h2>
      <p>
        Sunibgram is a campus social network made by students. It is not part of BINUS University. This page says what we
        do with information about you, under the Indonesian law on personal data (Law No. 27 of 2022). It counts for
        everyone with an account and everyone who writes to us.
      </p>

      <h2 id="what-we-collect">What we keep</h2>
      <ul>
        <li>
          <b>Your account</b>: BINUS email, name, username, faculty, campus and password. The password is stored as a
          one-way hash, so we cannot read it.
        </li>
        <li>
          <b>What you add to your profile</b>: photo, banner and bio. Birthday and gender only if you fill them in. Only
          you see those two, and we use them for nothing else.
        </li>
        <li>
          <b>What you make</b>: posts, replies, polls, events, communities, messages, photos and other files.
        </li>
        <li>
          <b>What you do</b>: likes, saves, reposts, votes, follows, blocks, mutes, the communities and events you join, and your
          own feeds.
        </li>
        <li>
          <b>When you read a conversation.</b> The others in it can see how far you read.
        </li>
        <li>
          <b>Changes to your profile</b>: your old and new name, username and campus, with the date.
        </li>
        <li>
          <b>Posts you saw.</b> Which posts were on your screen, how often and for how many seconds, and whether you
          opened the profile of the author from there or followed them. The author sees only totals and where people saw
          the post, never your name.
        </li>
        <li><b>Posts you marked Not interested.</b></li>
        <li><b>Reports and feedback</b> you send us.</li>
        <li>
          <b>Your IP address.</b> We use it for a few minutes to stop too many tries. It is also in the email that tells
          you about a new login, with the name of your browser. Our server log keeps it in a few cases, for example
          when somebody deletes an event or an admin decides something.
        </li>
      </ul>
      <p>
        One cookie keeps you logged in. We do not ask for your contacts or your location, and we do not follow you on other
        sites.
      </p>

      <h2 id="how-we-use-it">Why we may use it</h2>
      <ul>
        <li>
          <b>To give you the service you signed up for</b>: showing your posts to the right people, sending your messages,
          checking that you are a BINUS student, and emailing you codes and warnings about your account.
        </li>
        <li>
          <b>Because you agreed</b>: your birthday, gender, photo and bio. You can take that back at any time.
        </li>
        <li>
          <b>Because we need it to run a safe and useful app</b>: choosing the order of the posts in For you, counting
          views, stopping spam and abuse, and answering reports.
        </li>
        <li><b>Because a law tells us to.</b></li>
      </ul>
      <p>
        For you uses your likes, saves, replies, reposts and follows, your faculty, campus and communities, and the posts
        you saw or hid. It never uses your messages. You can read{' '}
        <Link href="/about/algorithm">how the feed works</Link>, or use Following, which shows the newest posts first.
      </p>
      <p>We do not sell your data. There are no advertisements and no trackers of other companies on Sunibgram.</p>

      <h2 id="who-sees-what">Who sees what</h2>
      <ul>
        <li>
          <b>Public posts</b> and posts in a public community: everyone with an account.
        </li>
        <li><b>Posts in a private community</b>: only its members.</li>
        <li><b>A private account</b>: only people you approve see your posts and your full profile.</li>
        <li><b>Messages</b>: the people in the conversation.</li>
        <li><b>Documents of an official event</b>: everyone who can open the event.</li>
        <li><b>24-hour posts</b>: only you see who liked them, and replies reach you as a message.</li>
        <li>
          <b>Admins of Sunibgram</b>: your name and email in the list of accounts, reported posts and profiles, and
          feedback. There is no page where they can read messages.
        </li>
      </ul>

      <h2 id="where">Where your data is</h2>
      <ul>
        <li>
          <b>Photos, videos and documents</b> are stored by Tencent Cloud in Jakarta.
        </li>
        <li>
          <b>Everything else</b> is in our own database, on a server that we rent from a hosting company.
        </li>
        <li>
          <b>Emails</b> that we send you, and that you send us, go through Google. They can be stored outside Indonesia.
        </li>
        <li>
          <b>GIFs</b> in messages come from KLIPY. When you search for one or look at one, KLIPY receives your IP address
          and the words you searched for, but not your name.
        </li>
      </ul>
      <p>We give these companies only what they need for this. We give data to an authority only when a law asks for it.</p>

      <h2 id="security">How we protect it</h2>
      <p>
        The text of messages is encrypted in our database. We hold the key, so this is not end-to-end encryption. Files in
        messages open only with a link that expires. Anyone who has the link to a photo in a post or a profile can open
        it.
      </p>
      <p>
        If personal data leaks, we tell the people it is about and the authority within 3 days: which data, when and how it
        happened, and what we did.
      </p>
      <p>
        Did you find a security problem? Write to <Mail /> with the subject <em>Security report</em>, and give us time to
        fix it before you tell others.
      </p>

      <h2 id="retention">How long we keep it</h2>
      <ul>
        <li>
          <b>Your account and what you make</b>: until you delete it.
        </li>
        <li>
          <b>Posts you saw</b>: 30 days after you last saw the post. The totals stay without your name.
        </li>
        <li><b>Codes by email</b>: they work for 10 minutes, and we delete them a week later.</li>
        <li><b>The server log</b>: a fixed size. The oldest lines go when it is full.</li>
      </ul>
      <p>
        <b>When you delete your account</b>, nobody can see it from that moment. After 30 days we delete it with your posts,
        messages, photos and files, and we email you that it is done. Logging in during those 30 days keeps the account.
        What stays: replies that others wrote to you, communities that have other members, and reports about you, without
        the link to your account.
      </p>

      <h2 id="your-controls">Your rights</h2>
      <ul>
        <li><b>See and correct</b> your profile in Edit profile and in Settings.</li>
        <li><b>Get a copy</b> of your data in a file that a computer can read.</li>
        <li><b>Take back your agreement</b> for your birthday or gender. We remove them.</li>
        <li><b>Limit or object</b> to what we do with your data, for example the order of posts in For you.</li>
        <li><b>Delete</b> a post, unsend a message, or delete your account in Settings, under Account.</li>
        <li><b>Complain</b> to the authority for personal data, or go to court, when you think we break the law.</li>
      </ul>
      <p>
        For anything that has no button, write to <Mail /> from your BINUS email. We answer within 3 days. Also write to us
        when you do not want to wait the 30 days after deleting your account.
      </p>

      <h2 id="age">If you are under 18</h2>
      <p>
        Ask a parent or guardian to agree before you create an account. They can write to us to see or delete your data.
      </p>

      <h2 id="changes">When this page changes</h2>
      <p>
        We change the date at the top. When a change matters for you, we email you before it counts.
      </p>
    </>
  );
}
