'use client';

import dynamic from 'next/dynamic';
import Link from 'next/link';
import { useParams, useRouter } from 'next/navigation';
import { useState } from 'react';
import { toast } from 'sonner';
import { PostList } from '@/components/feed/PostList';
import { Page } from '@/components/layout/Page';
import { PostSkeletons } from '@/components/post/PostSkeleton';
import { Empty } from '@/components/ui/Empty';
import { AlertTriangle, Link2, List, MoreHorizontal, Trash2 } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask } from '@/components/ui/Modal';
import { useAddFeed, useDeleteFeed, useFeed, useFeedPosts, useSaveFeed } from '@/hooks/useFeeds';
import { ApiError } from '@/lib/api';
import { copyLink } from '@/lib/copyLink';
import { errorText } from '@/lib/errorText';
import { whatIsInFeed, whyInFeed } from '@/lib/feedText';
import type { OpenFeed } from '@/lib/services/feeds';
import { useAuthStore } from '@/stores/authStore';

const FeedForm = dynamic(() => import('@/components/feed/FeedForm').then((m) => m.FeedForm), { ssr: false });
const FeedOrder = dynamic(() => import('@/components/feed/FeedOrder').then((m) => m.FeedOrder), { ssr: false });

type Opened = 'edit' | 'order' | 'delete' | 'share';

function OwnHead({ feed, onOpen }: { feed: OpenFeed; onOpen: (what: Opened) => void }) {
  return (
    <div className="feed-intro">
      <p>
        {whatIsInFeed(feed)} Newest first. {feed.is_public ? 'Anyone with the link can follow this feed.' : 'Only you see this feed.'}
      </p>
      <div className="feed-intro-buttons">
        <button type="button" className="button is-small" onClick={() => onOpen('edit')}>
          Edit feed
        </button>
        <button
          type="button"
          className="button is-small"
          onClick={() => (feed.is_public ? copyLink(`/feeds/${feed.id}`) : onOpen('share'))}
        >
          Share
        </button>
      </div>
    </div>
  );
}

function OthersHead({ feed }: { feed: OpenFeed }) {
  const add = useAddFeed(feed.id);
  return (
    <div className="feed-intro">
      <p>
        By{' '}
        <Link href={`/profile/${feed.owner_id}`} className="link">
          {feed.owner_name}
        </Link>
        . {whatIsInFeed(feed)} Newest first.
      </p>
      <button
        type="button"
        className={`button ${feed.added ? '' : 'is-solid'}`}
        // Not disabled while it saves: the button would lose the focus.
        onClick={() => !add.isPending && add.mutate(!feed.added)}
      >
        {feed.added ? 'Remove from your feeds' : 'Add to your feeds'}
      </button>
      {add.isError && (
        <p role="alert" className="error-text">
          {errorText(add.error, "Couldn't change your feeds. Try again.")}
        </p>
      )}
    </div>
  );
}

export default function FeedPage() {
  const id = Number(useParams<{ id: string }>().id);
  const router = useRouter();
  const myId = useAuthStore((s) => s.user?.id);
  const [opened, setOpened] = useState<Opened>();
  const { data: feed, error, refetch } = useFeed(id);
  // Asked for together with the feed. The server refuses them for itself.
  const posts = useFeedPosts(id, id > 0);
  const remove = useDeleteFeed();
  const share = useSaveFeed();
  const isMine = feed?.owner_id === myId;
  const close = () => {
    setOpened(undefined);
    remove.reset();
    share.reset();
  };

  if (!id || (error instanceof ApiError && error.status === 404)) {
    return (
      <Page title="Feed" back="/">
        <Empty title="No feed here" text="It was deleted, or its owner does not share it.">
          <Link href="/" className="button">
            Back to For you
          </Link>
        </Empty>
      </Page>
    );
  }

  const failed = (
    <Empty icon={<AlertTriangle size={26} />} title="Couldn't load this feed">
      <button type="button" className="button is-solid" onClick={() => void (feed ? posts.refetch() : refetch())}>
        Try again
      </button>
    </Empty>
  );
  if (!feed) {
    return (
      <Page title="Feed" back="/">
        {error ? failed : <PostSkeletons />}
      </Page>
    );
  }

  const menu = (
    <Menu
      label="Feed options"
      trigger={(props) => (
        <button {...props} className="icon-button" aria-label="Feed options">
          <MoreHorizontal size={22} />
        </button>
      )}
    >
      {(isMine || feed.added) && (
        <MenuItem icon={<List size={19} />} onSelect={() => setOpened('order')}>
          Order of your feeds
        </MenuItem>
      )}
      {feed.is_public && (
        <MenuItem icon={<Link2 size={19} />} onSelect={() => copyLink(`/feeds/${id}`)}>
          Copy link
        </MenuItem>
      )}
      {isMine && (
        <MenuItem danger icon={<Trash2 size={19} />} onSelect={() => setOpened('delete')}>
          Delete feed
        </MenuItem>
      )}
    </Menu>
  );

  return (
    <Page title={feed.name} back="/" extra={menu} phoneExtra={menu}>
      {isMine ? <OwnHead feed={feed} onOpen={setOpened} /> : <OthersHead feed={feed} />}
      <PostList
        name={`feed-${id}`}
        seenIn="other"
        query={posts}
        note={(post) => whyInFeed(feed, post.author, post.content)}
        failed={failed}
        empty={
          <Empty
            title="No posts in this feed yet"
            text={feed.topics.length ? 'Nobody has posted about these topics.' : 'The people in it have not posted.'}
          >
            {isMine && (
              <button type="button" className="button" onClick={() => setOpened('edit')}>
                Edit feed
              </button>
            )}
          </Empty>
        }
      />
      {opened === 'edit' && <FeedForm feed={feed} onDelete={() => setOpened('delete')} onClose={close} />}
      {opened === 'order' && <FeedOrder onClose={close} />}
      {opened === 'share' && (
        <Ask
          title={`Share ${feed.name}?`}
          text="Anyone with the link can then follow this feed. They see its topics, not who is in it."
          ok="Share and copy link"
          busy={share.isPending}
          error={share.isError ? errorText(share.error, "Couldn't share the feed. Try again.") : undefined}
          onOk={() =>
            share.mutate(
              { id, name: feed.name, topics: feed.topics, people: (feed.people ?? []).map((p) => p.user_id), is_public: true },
              {
                onSuccess: () => {
                  close();
                  copyLink(`/feeds/${id}`);
                },
              },
            )
          }
          onClose={close}
        />
      )}
      {opened === 'delete' && (
        <Ask
          title={`Delete ${feed.name}?`}
          text="Posts stay. Only the feed goes."
          ok="Delete feed"
          danger
          busy={remove.isPending}
          error={remove.isError ? errorText(remove.error, "Couldn't delete the feed. Try again.") : undefined}
          onOk={() =>
            remove.mutate(id, {
              onSuccess: () => {
                toast('Feed deleted');
                router.replace('/');
              },
            })
          }
          onClose={close}
        />
      )}
    </Page>
  );
}
