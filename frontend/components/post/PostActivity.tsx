'use client';

import { useState } from 'react';
import { EndlessList } from '@/components/shared/EndlessList';
import { PersonRow } from '@/components/shared/PersonRow';
import { Empty } from '@/components/ui/Empty';
import { ChevronRight, Heart, Quote, Repeat2, type AppIconType } from '@/components/ui/icons';
import { Modal } from '@/components/ui/Modal';
import { usePostList } from '@/hooks/usePostList';
import { getQuotes, getReactions, type Reaction, type ReactionPage, type ThreadItem } from '@/lib/services/threads';
import { PostCard } from './PostCard';
import { PostSkeletons } from './PostSkeleton';
import { QuotedPost } from './QuotedPost';

type Part = '' | 'likes' | 'reposts' | 'quotes';

const PARTS: [Exclude<Part, ''>, string, AppIconType][] = [
  ['likes', 'Likes', Heart],
  ['reposts', 'Reposts', Repeat2],
  ['quotes', 'Quotes', Quote],
];

function what({ liked, reposted }: Reaction): string {
  if (liked && reposted) return 'Liked and reposted';
  return liked ? 'Liked' : 'Reposted';
}

function People({ postId, kind, query }: { postId: number; kind: '' | 'likes' | 'reposts'; query?: ReturnType<typeof useReactions> }) {
  const own = useReactions(postId, kind, !query);
  return (
    <EndlessList
      className="people"
      query={query ?? own}
      id={(person) => person.user_id}
      row={(person) => (
        <PersonRow
          userId={person.user_id}
          username={person.username}
          avatarUrl={person.avatar_url}
          faculty={person.faculty_name}
          isFollowing={person.is_following}
          text={kind ? person.name || person.username : what(person)}
        />
      )}
      empty={<Empty title="Nobody to show" text="Likes and reposts show here." />}
    />
  );
}

function useReactions(postId: number, kind: '' | 'likes' | 'reposts', enabled = true) {
  return usePostList<ReactionPage>(['reactions', postId, kind], (params, token) => getReactions(postId, kind, params, token), {
    enabled,
    freshFor: 0,
  });
}

function Quotes({ postId }: { postId: number }) {
  const query = usePostList(['threads', 'quotes', postId], (params, token) => getQuotes(postId, params, token), { freshFor: 0 });
  return (
    <EndlessList
      query={query}
      id={(post) => post.id}
      row={(post) => <PostCard post={post} />}
      loading={<PostSkeletons />}
      empty={<Empty title="No quotes to show" />}
    />
  );
}

/** Who liked, reposted and quoted a post. */
export function PostActivity({ post, onClose }: { post: ThreadItem; onClose: () => void }) {
  const [part, setPart] = useState<Part>('');
  const all = useReactions(post.id, '');
  // The number of quotes comes with the list of people. Until then there is no row for it, not a 0.
  const counts = { likes: post.stats.likes, reposts: post.stats.reposts, quotes: all.data?.pages[0]?.meta.quotes };

  if (part) {
    return (
      <Modal
        key={part}
        title={PARTS.find(([name]) => name === part)![1]}
        closeLabel="Back"
        width={560}
       
        onClose={() => setPart('')}
      >
        {part === 'quotes' ? <Quotes postId={post.id} /> : <People postId={post.id} kind={part} />}
      </Modal>
    );
  }
  return (
    <Modal title="Activity" width={560} onClose={onClose}>
      <div className="post-activity-post">
        <QuotedPost id={post.id} post={post} still />
      </div>
      {PARTS.map(([name, label, Icon]) =>
        counts[name] === undefined ? null : counts[name] > 0 ? (
          <button key={name} type="button" className="post-activity-row" onClick={() => setPart(name)}>
            <Icon size={20} />
            <b>{label}</b>
            {counts[name]}
            <ChevronRight size={18} />
          </button>
        ) : (
          <p key={name} className="post-activity-row">
            <Icon size={20} />
            <b>{label}</b>0
          </p>
        ),
      )}
      <People postId={post.id} kind="" query={all} />
    </Modal>
  );
}
