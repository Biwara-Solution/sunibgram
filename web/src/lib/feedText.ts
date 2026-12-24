import type { OpenFeed } from './services/feeds.ts';

const list = new Intl.ListFormat('en-GB');

/** "Topics lab and kos, and posts by 2 people." */
export function whatIsInFeed({ topics, people_count }: Pick<OpenFeed, 'topics' | 'people_count'>): string {
  const words = topics.length > 0 && `Topic${topics.length > 1 ? 's' : ''} ${list.format(topics)}`;
  const people = people_count > 0 && `osts by ${people_count} ${people_count === 1 ? 'person' : 'people'}`;
  if (words) return people ? `${words}, and p${people}.` : `${words}.`;
  return people ? `P${people}.` : '';
}

/** How the server reads a topic as well. */
export const cleanTopic = (text: string) => text.trim().replace(/^#+/, '').trim().replace(/\s+/g, ' ').toLowerCase();

// The same signs as `aroundWord` in the backend, so the line above a post names the right topic.
const AROUND = String.raw`[ \n\t\r#(.,?!:;)"'/@*+=~&%$<>{}|\x60^\\\-\[\]]`;

/** Why a post is in the feed. */
export function whyInFeed(feed: OpenFeed, author: { id: number; username: string }, content: string): string | undefined {
  if (feed.people?.some((p) => p.user_id === author.id)) return `You added ${author.username}`;
  const topic = [...feed.topics]
    .sort((a, b) => b.length - a.length)
    .find((t) => new RegExp(`(^|${AROUND})${t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}($|${AROUND})`, 'i').test(content));
  return topic && `Topic: ${topic}`;
}
