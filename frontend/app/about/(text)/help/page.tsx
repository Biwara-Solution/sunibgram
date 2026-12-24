import type { Metadata } from 'next';
import Link from 'next/link';

export const metadata: Metadata = {
  title: 'Help',
  description: 'Answers about joining, your account, communities, events and reports.',
};

export default function HelpPage() {
  return (
    <>
      <h1>Help</h1>
      <p>
        Is your question not here? Write to <a href="mailto:sunibgram@gmail.com">sunibgram@gmail.com</a>.
      </p>

      <h2>Who can join?</h2>
      <p>Everyone with a @binus.ac.id email. You get a code by email to show that the address is yours.</p>

      <h2>The code did not arrive</h2>
      <p>
        Look in Junk first. A code works for 10 minutes, and you can ask for a new one on the same screen. After three codes,
        wait 10 minutes.
      </p>

      <h2>I forgot my password</h2>
      <p>
        <Link href="/forgot-password">Reset it</Link> with a code that we send to your BINUS email.
      </p>

      <h2>Can I change my name, username or faculty?</h2>
      <p>
        Your name and username, yes. Open Edit profile. It also says when you can change them again. The faculty stays as you
        chose it when you joined. Write to us if it is wrong.
      </p>

      <h2>What is the difference between a public and a private community?</h2>
      <p>
        Everyone can read and join a public community. A private one asks its admins first, and only members read the posts.
      </p>

      <h2>Why is an event official?</h2>
      <p>
        Its organiser sent a document, and an admin checked it. Every student can also put an unofficial event on the calendar.
        Nobody checks those first.
      </p>

      <h2>Why do I see this post?</h2>
      <p>
        Open the menu of the post and choose Why you see this. <Link href="/about/algorithm">How the feed works</Link> explains
        the rest.
      </p>

      <h2>How do I report something?</h2>
      <p>Open the menu of the post or the profile and choose Report. An admin reads it. The person is not told who sent it.</p>

      <h2>Can I delete my account?</h2>
      <p>
        Yes, in Settings, under Account. Nobody can see your account from then on, and after 30 days it is deleted for good.
        Log in before that to keep it.
      </p>
    </>
  );
}
