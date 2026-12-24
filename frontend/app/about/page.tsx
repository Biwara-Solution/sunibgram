import type { Metadata } from 'next';
import Link from 'next/link';
import { JoinBox, JoinButton } from '@/components/about/AboutHeader';
import { SampleChat, SampleCommunities, SampleEvents, SampleFeed } from '@/components/about/Samples';

export const metadata: Metadata = {
  title: 'About',
  description: 'Posts, communities, messages and events for BINUS students.',
};

const PROMISES = [
  ['A BINUS email, always', 'Every account belongs to a @binus.ac.id address that we check with a code.'],
  ['Built around campus', 'Your faculty shows beside your name, and your faculty and communities each have a feed.'],
  ['The feed says why', 'The menu of each post tells you why it is there. You can say Not interested.'],
  ['Ours, not official', 'Students build this. It is not a BINUS product.'],
];

export default function AboutPage() {
  return (
    <main className="about-main">
      <section className="about-hero">
        <div>
          <h1>Make your binus account do more</h1>
          <p>
            Posts, communities, messages and events for BINUS students. You need a @binus.ac.id email to join, so everyone
            you meet here is from campus.
          </p>
          <div className="about-buttons">
            <JoinButton />
            <Link href="/about/algorithm" className="button">
              How the feed works
            </Link>
          </div>
        </div>
        <SampleFeed />
      </section>

      <section id="what" className="about-communities">
        <div>
          <h2>Run your club in the open, or behind a door</h2>
          <p>Public communities let anyone in. Private ones ask first. Admins accept people, pin posts and set the rules.</p>
        </div>
        <SampleCommunities />
      </section>

      <section className="about-two">
        <div>
          <h2>Know what is on this week</h2>
          <p>Any student can put an event on the calendar. An admin checks the official ones first.</p>
          <SampleEvents />
        </div>
        <div>
          <h2>Message anyone on campus</h2>
          <p>One to one or in a group. Send photos, GIFs and voice notes.</p>
          <SampleChat />
        </div>
      </section>

      <section>
        <h2>What we hold on to</h2>
        <dl className="about-list">
          {PROMISES.map(([name, text]) => (
            <div key={name}>
              <dt>{name}</dt>
              <dd>{text}</dd>
            </div>
          ))}
        </dl>
      </section>

      <JoinBox />
    </main>
  );
}
