import type { Metadata } from 'next';
import Link from 'next/link';
import { formatNewsDate, getNewsBySlug } from '@/lib/news';

const item = getNewsBySlug('sunibgram-enters-beta')!;

export const metadata: Metadata = { title: item.title, description: item.lede };

export default function BetaNewsPage() {
  return (
    <>
      <h1>{item.title}</h1>
      <time dateTime={item.date}>{formatNewsDate(item.date)}</time>
      <p>
        Today we open Sunibgram to everyone with a @binus.ac.id email. It was a private test until now. From today anyone on
        campus can sign in, set up a profile and post.
      </p>

      <h2>What works now</h2>
      <ul>
        <li>Joining with your BINUS email and a code.</li>
        <li>Posts: write, reply, like, save and repost.</li>
        <li>Profiles, with a photo and a bio, and following each other.</li>
        <li>Communities for your club, study group or interest, with rules, roles and join requests.</li>
        <li>A feed of your own faculty, and feeds you make from topics and people.</li>
        <li>Messages, one to one and in groups, with photos, GIFs and voice notes.</li>
        <li>Events, with a check by an admin for the official ones.</li>
        <li>Search, mentions, private accounts and Activity that arrives at once.</li>
      </ul>

      <h2>How to join</h2>
      <p>
        <Link href="/signup">Create an account</Link> with your BINUS email and the code we send. There is no waiting list and
        you need no invitation.
      </p>
      <p>Is something broken, or do you have an idea? Choose Send feedback in the menu.</p>
    </>
  );
}
