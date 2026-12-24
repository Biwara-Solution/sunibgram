import type { Metadata } from 'next';
import Link from 'next/link';

export const metadata: Metadata = {
  title: 'Terms',
  description: 'The rules for using Sunibgram.',
};

export default function TermsPage() {
  return (
    <>
      <h1>Terms</h1>
      <time dateTime="2026-12">Last changed December 2026</time>

      <h2 id="acceptance">Acceptance of these terms</h2>
      <p>
        By creating an account or using Sunibgram, you agree to be bound by these terms. If you do not agree, please do
        not create an account or use the service.
      </p>
      <p>
        Sunibgram is operated by a team of students, independently of BINUS University. Throughout this document,
        &ldquo;we&rdquo;, &ldquo;us&rdquo;, and &ldquo;Sunibgram&rdquo; refer to that team.
      </p>

      <h2 id="eligibility">Who can use Sunibgram</h2>
      <p>Sunibgram is open only to BINUS students. To create an account you must:</p>
      <ul>
        <li>Have a valid @binus.ac.id email address and complete verification by email.</li>
        <li>Provide accurate information for your profile, including your faculty.</li>
        <li>Hold no more than one Sunibgram account at a time.</li>
        <li>Ask a parent or guardian to agree first if you are under 18.</li>
      </ul>
      <p>We may close an account when we have a good reason to believe that these points are not true for it.</p>

      <h2 id="your-account">Your account</h2>
      <p>
        You are responsible for what happens under your account. Keep your password private, and don&apos;t share login
        details. If you suspect someone else has accessed your account, change your password and let us know.
      </p>
      <p>
        You can edit your profile, change your password and delete your account at any time in Settings.
        A deleted account is hidden at once and gone for good after 30 days. Logging in during those days keeps it. The{' '}
        <Link href="/about/privacy#retention">Privacy page</Link> says what is deleted.
      </p>

      <h2 id="your-content">Your content</h2>
      <p>
        You keep ownership of the posts, replies, messages, files, images, polls, and other content you post on
        Sunibgram (your <em>Content</em>).
      </p>
      <p>
        By posting Content, you grant Sunibgram a non-exclusive, royalty-free licence to host, display, and distribute
        it on the service, only as necessary to show it to the people you intended (your followers, the community you
        posted in, the people you sent it to, etc.). This ends when you delete the Content or your account.
      </p>
      <p>
        You confirm that you have the right to post your Content. For example, that you own the media you upload or have
        permission to share it.
      </p>

      <h2 id="acceptable-use">Acceptable use</h2>
      <p>To keep Sunibgram useful and safe for campus, you agree not to:</p>
      <ul>
        <li>Harass, threaten, dox, or impersonate other students.</li>
        <li>Post content that is illegal, sexually explicit, violent, or designed to incite hate.</li>
        <li>Share academic dishonesty material (exam leaks, paid assignment services, etc.).</li>
        <li>Spam, scrape, or otherwise automate the service without our written permission.</li>
        <li>Circumvent moderation actions, blocks, bans, or rate limits.</li>
        <li>Attempt to break into, probe, or stress-test the service outside our security-report process.</li>
        <li>Use Sunibgram for commercial promotion that isn&apos;t clearly a campus event or community.</li>
      </ul>
      <p>We may remove Content that breaks these rules, and close the account behind it.</p>

      <h2 id="communities">Communities and moderation</h2>
      <p>
        Communities are run by their admins. They write its rules and keep them, and can remove or ban members.
      </p>
      <p>
        We may step in if a community is being used to break these terms, but day-to-day moderation is a community-level
        responsibility.
      </p>

      <h2 id="reports">Reports and enforcement</h2>
      <p>
        Anyone with an account can report a post or a profile they believe breaks the rules. An admin reads
        every report. The person is not told who sent it.
      </p>
      <p>
        When we remove a post, its author gets the reason in Activity. For serious or repeated cases we close the account.
        If you think we were wrong, write to <a href="mailto:sunibgram@gmail.com">sunibgram@gmail.com</a>.
      </p>

      <h2 id="intellectual-property">Sunibgram intellectual property</h2>
      <p>
        The Sunibgram name, logo, and the software that powers the service belong to the Sunibgram team. You may not
        copy the source code, scrape branding, or present yourself as Sunibgram without our written permission.
      </p>

      <h2 id="termination">Termination</h2>
      <p>
        You can delete your account in Settings at any time. We can close your account if you break these
        terms, if your eligibility changes (for example, you are no longer a BINUS student), or if we&apos;re required
        to do so by law.
      </p>

      <h2 id="disclaimer">Disclaimer of warranties</h2>
      <p>
        Sunibgram is provided <em>as is</em> and <em>as available</em>. We do our best to keep it running, but we
        don&apos;t promise it will be free of bugs, outages, or data loss. Always keep your own copies of anything
        important.
      </p>
      <p>
        Sunibgram is a student project. While we take security and reliability seriously, we are not an enterprise
        vendor and don&apos;t offer service-level guarantees.
      </p>

      <h2 id="liability">Limitation of liability</h2>
      <p>
        To the extent permitted by applicable law, Sunibgram and its team are not liable for indirect, incidental, or
        consequential damages arising from your use of the service. Nothing in these terms takes away a right that the law
        gives you.
      </p>

      <h2 id="changes">Changes to these terms</h2>
      <p>
        We may update these terms when the service changes. The date above always reflects the most recent revision.
        When a change matters for you, we email you before it counts. If you do not agree with it, you can delete your
        account before then. Using Sunibgram after that means you accept the new terms.
      </p>

      <h2 id="governing-law">Governing law</h2>
      <p>
        These terms are governed by the laws of the Republic of Indonesia. Any dispute that we can&apos;t resolve
        informally will be handled in the courts of Jakarta.
      </p>

      <h2 id="contact">Contact</h2>
      <p>Questions about these terms? Write to <a href="mailto:sunibgram@gmail.com">sunibgram@gmail.com</a>.</p>
    </>
  );
}
