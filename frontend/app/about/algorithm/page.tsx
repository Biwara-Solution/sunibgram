import type { Metadata } from 'next';

export const metadata: Metadata = {
  title: 'How the feed works',
  description: 'What For you looks at, in which order, and how you can correct it.',
};

// The order follows the numbers in for_you_rank.go. Change this page when they change.
const ACTIONS = [
  ['A reply from you', 'Counts most. Talk is the point of the app.'],
  ['You sharing it', 'Sending a post to a friend says a lot.'],
  ['You following them', 'You want more from this person.'],
  ['You saving it', 'You want it again later.'],
  ['Opening their profile', 'Then liking something there.'],
  ['Time you stay', 'Only while the post is on your screen.'],
  ['A like', 'Counts a little. Likes are easy.'],
  ['You scrolling past', 'Counts against the post.'],
  ['Not interested', 'Counts against it a lot.'],
  ['Block, mute or report', 'Counts against it most.'],
];

export default function FeedPage() {
  return (
    <main className="prose about-feed">
      <h1>How the feed works</h1>
      <p>
        For you guesses which posts you would answer, share or save, and puts those first. Following does not guess. It shows
        the people you follow, newest first.
      </p>

      <h2>What the guess is made of</h2>
      <p>
        Who you talk to, what topics you like, what your communities and faculty post, and how other people reacted. We add up
        the chance of each action below.
      </p>
      <dl className="about-list is-small">
        {ACTIONS.map(([name, text]) => (
          <div key={name}>
            <dt>{name}</dt>
            <dd>{text}</dd>
          </div>
        ))}
      </dl>

      <h2>Newer posts go first when it is close</h2>
      <p>
        A post loses half of its strength after 12 hours. A good post from this morning can still beat a dull one from now.
      </p>

      <h2>Nobody fills your screen</h2>
      <p>
        After a post, the same person has to wait for three others. One place near the top is kept for a new post that few
        people have seen, so a first post gets a chance.
      </p>

      <h2>You will not see it again and again</h2>
      <p>
        Each time a post passes your screen it drops. After three times it goes to the end of For you. We keep what you saw for
        30 days, then delete it.
      </p>

      <h2>You can correct it</h2>
      <p>
        Open the menu on any post and choose Not interested. That post goes away, and you get fewer like it. You can undo it
        right after.
      </p>

      <h2>What it does not use</h2>
      <p>Your messages are never read for this. There is no AI model in the feed. It is a formula, and these are its parts.</p>
    </main>
  );
}
