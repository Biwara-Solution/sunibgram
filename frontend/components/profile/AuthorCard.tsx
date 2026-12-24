'use client';

import Link from 'next/link';
import { Avatar } from '@/components/shared/Avatar';
import { FacultyTag } from '@/components/shared/FacultyTag';
import { FollowButton } from '@/components/shared/FollowButton';
import { MessageButton } from '@/components/shared/MessageButton';
import { useProfile } from '@/hooks/useProfile';
import { useThreadChain } from '@/hooks/useThread';
import { shortCount } from '@/lib/utils';
import { useAuthStore } from '@/stores/authStore';

/** Who wrote the open post. Uses the data that the page has loaded. */
export function AuthorCard({ postId }: { postId: number }) {
  const myId = useAuthStore((s) => s.user?.id);
  const authorId = useThreadChain(postId).post?.author.id;
  const { data: author } = useProfile(authorId);
  if (!author) return null;
  const followers = author.followers_count ?? 0;
  return (
    <section className="author-card">
      <div className="author-card-head">
        <div>
          <Link href={`/profile/${author.id}`} className="link truncate">
            {author.name || author.username}
          </Link>
          <p>
            <span className="truncate">{author.username}</span>
            <FacultyTag name={author.faculty?.faculty_name} />
          </p>
        </div>
        <Avatar username={author.username} avatarUrl={author.avatar} size={52} />
      </div>
      {author.bio && <p className="author-card-bio">{author.bio}</p>}
      <p className="author-card-count">
        {shortCount(followers)} {followers === 1 ? 'follower' : 'followers'}
      </p>
      {author.id !== myId && (
        <div className="author-card-buttons">
          <FollowButton
            key={String(author.is_following)}
            userId={author.id}
            username={author.username}
            initialFollowing={!!author.is_following}
            isPrivate={author.is_private}
          />
          <MessageButton userId={author.id} />
        </div>
      )}
    </section>
  );
}
