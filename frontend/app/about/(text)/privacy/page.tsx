import type { Metadata } from 'next';

export const metadata: Metadata = {
  title: 'Privacy',
  description: 'What Sunibgram keeps about you, what it is used for, and who sees it.',
};

export default function PrivacyPage() {
  return (
    <>
      <h1>Privacy</h1>
      <time dateTime="2026-12">Last changed December 2026</time>

      <h2 id="who-we-are">Who this notice applies to</h2>
      <p>
        This notice describes how the Sunibgram service handles personal information. Sunibgram is a student-built
        campus social network operated independently and is not officially affiliated with BINUS University.
      </p>
      <p>It applies to everyone who creates an account, browses content, or communicates with us through Sunibgram.</p>

      <h2 id="what-we-collect">Information we collect</h2>
      <p>We collect only what we need to run the service responsibly.</p>
      <ul>
        <li>
          <b>Account information</b>: your verified @binus.ac.id email address, chosen username, display name, faculty,
          campus, and password (stored as a one-way hash). Gender and birthday only if you fill them in, and only you
          can see them.
        </li>
        <li>
          <b>Content you post</b>: posts, replies, polls, community posts, direct messages, files and media you upload,
          and reactions you give.
        </li>
        <li>
          <b>Usage signals</b>: basic logs of which features you use, when, and from which device, used to keep the
          service stable and to investigate abuse.
        </li>
        <li>
          <b>Posts you saw.</b> Which posts were on your screen, how often and for how many seconds, and whether you
          opened the profile of the author from there or followed them. We delete each record 30 days after you last
          saw the post. The author sees only totals and where people saw the post, never your name.
        </li>
        <li><b>Posts you marked Not interested.</b> Kept until you undo it or the post is deleted.</li>
        <li>
          <b>Technical metadata</b>: IP address, browser, and device type, kept only as long as needed for security and
          rate-limiting.
        </li>
      </ul>
      <p>
        We do not collect contact lists, browsing history outside Sunibgram, or location beyond what is implied by your
        network address.
      </p>

      <h2 id="how-we-use-it">How we use your information</h2>
      <p>We use the information above only to:</p>
      <ul>
        <li>Provide and improve the Sunibgram features you sign up for.</li>
        <li>Verify that each account belongs to a BINUS student.</li>
        <li>
          Show the right content to the right people (faculty feeds, communities you joined, conversations you&apos;re
          part of).
        </li>
        <li>
          Choose and order the posts in For you. We use your likes, saves, replies, reposts and follows, your faculty,
          campus and communities, and the posts you saw or hid. We never use your messages for this.
        </li>
        <li>Protect the platform from spam, abuse, and unauthorized access.</li>
        <li>Respond to your support requests and reports.</li>
      </ul>
      <p>
        We do not sell your data, rent it out to advertisers, or build advertising profiles. There are no third-party ad
        trackers on Sunibgram.
      </p>

      <h2 id="who-sees-what">Who sees your content</h2>
      <p>By default, content visibility follows where you posted it:</p>
      <ul>
        <li><b>Public posts</b> are visible to everyone who has an account.</li>
        <li>
          <b>Posts in a public community</b> are visible to everyone who has an account. Posts in a private community
          are visible only to its members.
        </li>
        <li><b>Direct messages and group rooms</b> are visible only to the people you sent them to.</li>
        <li>
          <b>Faculty feeds</b> show posts authored by people in the same faculty. The other rules on this list still
          count.
        </li>
      </ul>
      <p>
        If you switch your account to private from your settings, only people you approve can see your full profile and
        posts.
      </p>

      <h2 id="your-controls">Your controls</h2>
      <p>You stay in charge of your information.</p>
      <ul>
        <li><b>Edit your profile and photo</b> from your profile page.</li>
        <li><b>Block, mute or unfollow</b> anyone from their profile.</li>
        <li><b>Unsend messages</b> to remove them from a conversation for everyone.</li>
        <li><b>Switch to a private account</b> so new followers need your approval.</li>
        <li>
          <b>Delete your account</b>. There is no button for this yet, so write to{' '}
          <a href="mailto:support@sunibgram.com">support@sunibgram.com</a>.
        </li>
      </ul>
      <p>
        For anything that settings don&apos;t cover, including a copy of your data, write to{' '}
        <a href="mailto:support@sunibgram.com">support@sunibgram.com</a>.
      </p>

      <h2 id="security">How we protect your information</h2>
      <p>
        Passwords are hashed before storage. We never store them in plain text. Sessions use short-lived tokens
        refreshed through a secure, httpOnly cookie.
      </p>
      <p>
        Files in messages open only with a link that expires. Anyone who has the link to a photo in a post or a profile
        can open it. We patch the operating system and dependencies on a regular cadence and treat security reports with
        priority.
      </p>
      <p>
        If you believe you&apos;ve found a security issue, please write directly to{' '}
        <a href="mailto:support@sunibgram.com">support@sunibgram.com</a> with the subject <em>Security report</em> and
        give us a reasonable window to respond before public disclosure.
      </p>

      <h2 id="retention">How long we keep data</h2>
      <p>
        Content you posted stays on Sunibgram until you delete it or your account. When you delete your account, your
        active content is removed from the service. Some operational logs may be retained for a short period for safety,
        fraud prevention, and to satisfy legal obligations.
      </p>

      <h2 id="changes">Changes to this notice</h2>
      <p>
        We update this notice when our practices change. The date above always reflects the most recent revision. For
        substantial changes we&apos;ll surface a notice inside the app the next time you sign in.
      </p>

      <h2 id="contact">Contact</h2>
      <p>
        Questions about how Sunibgram handles your information? Write to{' '}
        <a href="mailto:support@sunibgram.com">support@sunibgram.com</a>. We read every message, usually within a couple
        of working days.
      </p>
    </>
  );
}
