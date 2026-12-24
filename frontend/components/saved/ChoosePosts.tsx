'use client';

import { useState } from 'react';
import { Modal } from '@/components/ui/Modal';
import { useInCollection, useSavedPosts } from '@/hooks/useCollections';
import { postIdOf } from '@/lib/threadCache';
import { offWhile } from '@/lib/offWhile';

interface ChoosePostsProps {
  collectionId: number;
  /** Posts that are already in the collection. */
  has: Set<number>;
  onClose: () => void;
}

/** Saved posts to put in a collection. */
export function ChoosePosts({ collectionId, has, onClose }: ChoosePostsProps) {
  const saved = useSavedPosts();
  const put = useInCollection();
  const [chosen, setChosen] = useState<number[]>([]);
  const posts = (saved.data?.pages.flatMap((page) => page.data) ?? []).filter((post) => !has.has(postIdOf(post)));

  const add = () => {
    chosen.forEach((postId) => put.mutate({ collectionId, postId, on: true }));
    onClose();
  };

  return (
    <Modal
      title="Add saved posts"
      closeLabel="Cancel"
      width={480}
      onClose={onClose}
      footer={
        <button type="button" className="button is-solid" disabled={chosen.length === 0} onClick={add}>
          {chosen.length > 1 ? `Add ${chosen.length} posts` : 'Add post'}
        </button>
      }
    >
      {saved.isPending && <span className="bone" style={{ height: 180, margin: 20 }} />}
      {saved.isError && (
        <p role="alert" className="list-note">
          Couldn&apos;t load saved posts.{' '}
          <button type="button" className="link" onClick={() => void saved.refetch()}>
            Try again
          </button>
        </p>
      )}
      {saved.isSuccess && posts.length === 0 && !saved.hasNextPage && (
        <p className="list-note">
          {has.size > 0 ? 'Every saved post is in this collection.' : 'Save a post first. Tap the bookmark under it.'}
        </p>
      )}
      {posts.map((post) => {
        const id = postIdOf(post);
        return (
          <label key={post.id} className="choose-post">
            <span>
              <b>{post.author.username}</b>
              <span className="truncate">{post.content || 'Photo or video'}</span>
            </span>
            <input
              type="checkbox"
              checked={chosen.includes(id)}
              onChange={(e) => setChosen(e.target.checked ? [...chosen, id] : chosen.filter((other) => other !== id))}
            />
          </label>
        );
      })}
      {saved.hasNextPage && (
        <p className="list-note">
          <button type="button" className="button is-small" {...offWhile(saved.isFetching)} onClick={() => void saved.fetchNextPage()}>
            Show more
          </button>
        </p>
      )}
    </Modal>
  );
}
