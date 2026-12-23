'use client';

import dynamic from 'next/dynamic';
import Link from 'next/link';
import { useSearchParams } from 'next/navigation';
import { useState } from 'react';
import { toast } from 'sonner';
import { PostList } from '@/components/feed/PostList';
import { Page } from '@/components/layout/Page';
import { PostSkeletons } from '@/components/post/PostSkeleton';
import { ReportWindow } from '@/components/post/ReportWindow';
import { Avatar } from '@/components/shared/Avatar';
import { FacultyTag } from '@/components/shared/FacultyTag';
import { FollowButton } from '@/components/shared/FollowButton';
import { MediaGrid } from '@/components/shared/MediaGrid';
import { MessageButton } from '@/components/shared/MessageButton';
import { AlertTriangle, Ban, Camera, ChevronRight, Flag, ImageIcon, Link2, Lock, MoreHorizontal, Settings, VolumeX } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { DialogShell } from '@/components/ui/Modal';
import { useAccountAction } from '@/hooks/useAccountAction';
import { useIsRequested } from '@/hooks/useFollowRequests';
import { useInfiniteScroll } from '@/hooks/useInfiniteScroll';
import { useMyProfile } from '@/hooks/useMyProfile';
import { useProfile } from '@/hooks/useProfile';
import { useProfileMedia, useProfilePosts, type ProfileList } from '@/hooks/useProfilePosts';
import { ApiError } from '@/lib/api';
import type { UserProfile } from '@/lib/services/profile';
import { buildProfileShareUrl } from '@/lib/shareUrl';
import { parseTime, shortCount } from '@/lib/utils';
import { useAuthStore } from '@/stores/authStore';
import { useComposeStore } from '@/stores/composeStore';

const EditProfile = dynamic(() => import('./EditProfile').then((m) => m.EditProfile));

const TABS = [
  ['threads', 'Threads'],
  ['replies', 'Replies'],
  ['media', 'Media'],
  ['reposts', 'Reposts'],
] as const;

export function ProfileView({ userId }: { userId: number }) {
  const isOwn = useAuthStore((s) => s.user?.id) === userId;
  const mine = useMyProfile();
  const theirs = useProfile(isOwn ? undefined : userId);
  const { data: user, error, refetch } = isOwn ? mine : theirs;

  if (user) return isOwn ? <OwnProfile user={user} /> : <OtherProfile user={user} />;
  const gone = !(userId > 0) || (error instanceof ApiError && error.status === 404);
  return (
    <Page title="Profile" back={isOwn ? undefined : '/'}>
      {gone ? (
        <Empty title="No account here" text="The link is wrong, or the account was deleted.">
          <Link href="/explore" className="button">
            Search for someone
          </Link>
        </Empty>
      ) : error ? (
        <Empty icon={<AlertTriangle size={26} />} title="Couldn't load this profile">
          <button type="button" className="button is-solid" onClick={() => void refetch()}>
            Try again
          </button>
        </Empty>
      ) : (
        <ProfileSkeleton />
      )}
    </Page>
  );
}

function ProfileSkeleton() {
  return (
    <>
      <div role="status" aria-label="Loading profile" className="profile-head">
        <div className="profile-top">
          <div style={{ flex: 1 }}>
            <span className="bone" style={{ width: 160, height: 24 }} />
            <span className="bone" style={{ width: 110, height: 14, marginTop: 12 }} />
          </div>
          <span className="bone" style={{ width: 76, height: 76, borderRadius: '50%' }} />
        </div>
        <span className="bone" style={{ width: '70%', height: 14, marginTop: 18 }} />
        <span className="bone" style={{ height: 44, marginTop: 18, borderRadius: 8 }} />
      </div>
      <PostSkeletons />
    </>
  );
}

async function shareProfile(userId: number) {
  const url = buildProfileShareUrl(userId);
  // The phone has its own share window. A computer gets the link.
  if (navigator.share && window.matchMedia('(pointer: coarse)').matches) {
    await navigator.share({ url }).catch(() => {});
    return;
  }
  await navigator.clipboard.writeText(url).then(
    () => toast('Link copied'),
    () => toast.error("Couldn't copy the link"),
  );
}

function OwnProfile({ user }: { user: UserProfile }) {
  const [editing, setEditing] = useState(false);
  const settings = (
    <Link href="/settings" aria-label="Settings" className="icon-button">
      <Settings size={22} />
    </Link>
  );
  return (
    <Page title={user.username} extra={settings} phoneExtra={settings}>
      <Head user={user} canOpenPeople>
        <button type="button" className="button" onClick={() => setEditing(true)}>
          Edit profile
        </button>
        <button type="button" className="button" onClick={() => void shareProfile(user.id)}>
          Share profile
        </button>
      </Head>
      {!user.avatar && (
        <section className="profile-todo">
          <h2>One thing left to set up</h2>
          <button type="button" onClick={() => setEditing(true)}>
            <Camera size={22} />
            <span>
              <b>Add a photo</b>
              <span>People recognise you faster in class</span>
            </span>
            <ChevronRight size={18} />
          </button>
        </section>
      )}
      <Posts user={user} isOwn />
      {editing && <EditProfile profile={user} onClose={() => setEditing(false)} />}
    </Page>
  );
}

function OtherProfile({ user }: { user: UserProfile }) {
  const { act, isPending } = useAccountAction(user.id, user.username);
  const requested = useIsRequested(user.id);
  const [reporting, setReporting] = useState(false);
  const name = user.username;
  const locked = !!user.is_private && !user.is_following;

  const menu = (
    <Menu
      label={name}
      trigger={(props) => (
        <button {...props} className="icon-button" aria-label={`More options for ${name}`}>
          <MoreHorizontal size={22} />
        </button>
      )}
    >
      <MenuItem icon={<Link2 size={19} />} onSelect={() => void shareProfile(user.id)}>
        Copy link to profile
      </MenuItem>
      <hr />
      {!user.is_blocked && (
        <MenuItem icon={<VolumeX size={19} />} onSelect={() => act({ kind: 'mute', on: !user.is_muted })}>
          {user.is_muted ? 'Unmute' : 'Mute'} {name}
        </MenuItem>
      )}
      <MenuItem danger icon={<Ban size={19} />} onSelect={() => act({ kind: 'block', on: !user.is_blocked })}>
        {user.is_blocked ? 'Unblock' : 'Block'} {name}
      </MenuItem>
      <MenuItem danger icon={<Flag size={19} />} onSelect={() => setReporting(true)}>
        Report
      </MenuItem>
    </Menu>
  );

  return (
    <Page title={name} back="/" extra={menu} phoneExtra={menu}>
      <Head user={user} canOpenPeople={!locked && !user.is_blocked}>
        {user.is_blocked ? (
          <button type="button" className="button" disabled={isPending} onClick={() => act({ kind: 'block', on: false })}>
            Unblock
          </button>
        ) : (
          <>
            <FollowButton
              key={String(user.is_following)}
              userId={user.id}
              username={name}
              initialFollowing={!!user.is_following}
              isPrivate={user.is_private}
              className="button is-solid"
            />
            <MessageButton userId={user.id} className="button" />
          </>
        )}
      </Head>
      {user.is_blocked ? (
        <Empty title="You blocked this account" text="You do not see each other's posts or messages." />
      ) : locked ? (
        <Empty
          icon={<Lock size={26} />}
          title="This account is private"
          text={requested ? `You see their posts when ${name} says yes.` : `Follow ${name} to see their posts.`}
        />
      ) : (
        <Posts user={user} />
      )}
      {reporting && <ReportWindow target={{ user: user.id }} onClose={() => setReporting(false)} />}
    </Page>
  );
}

function about(user: UserProfile): string {
  const place = [user.faculty?.faculty_name, user.faculty_location?.name.replace(/^BINUS /i, '')].filter(Boolean).join(', ');
  const since = parseTime(user.created_at ?? '');
  // A blocked account comes without its date, and the server writes that as the year 1.
  const joined = since.getFullYear() > 2000 && since.toLocaleDateString('en-GB', { month: 'long', year: 'numeric' });
  return [place, joined && `Joined ${joined}`].filter(Boolean).join('. ');
}

interface HeadProps {
  user: UserProfile;
  /** The two lists of people are open to the reader. */
  canOpenPeople: boolean;
  children: React.ReactNode;
}

function Head({ user, canOpenPeople, children }: HeadProps) {
  const [photo, setPhoto] = useState(false);
  const followers = user.followers_count ?? 0;
  const counts = [
    ['followers', `${shortCount(followers)} ${followers === 1 ? 'follower' : 'followers'}`],
    ['following', `${shortCount(user.following_count ?? 0)} following`],
  ];
  return (
    <section className="profile-head">
      <div className="profile-top">
        <div>
          <h2>{user.name || user.username}</h2>
          <p>
            <span className="truncate">{user.username}</span>
            <FacultyTag name={user.faculty?.faculty_name} />
          </p>
        </div>
        {user.avatar ? (
          <button type="button" aria-label="Show the photo larger" onClick={() => setPhoto(true)}>
            <Avatar username={user.username} avatarUrl={user.avatar} size={76} />
          </button>
        ) : (
          <Avatar username={user.username} size={76} />
        )}
      </div>
      {user.bio && <p className="profile-bio">{user.bio}</p>}
      <div className="profile-facts">
        <p>
          <Link href={`/about-profile/${user.id}`} className="link">
            {about(user)}
          </Link>
        </p>
        {/* A blocked account comes without its counts. */}
        {!user.is_blocked && (
          <p>
            {counts.map(([list, text], i) => (
              <span key={list}>
                {i > 0 && ', '}
                {canOpenPeople ? (
                  <Link href={`/profile/${user.id}/followers${list === 'following' ? '?tab=following' : ''}`} className="link">
                    {text}
                  </Link>
                ) : (
                  text
                )}
              </span>
            ))}
          </p>
        )}
        {user.followed_by.length > 0 && <p>Followed by {user.followed_by.join(' and ')}</p>}
        {user.follows_you && <p>Follows you</p>}
      </div>
      <div className="profile-buttons">{children}</div>
      {photo && user.avatar && (
        <DialogShell label={`Photo of ${user.username}`} width={440} onClose={() => setPhoto(false)}>
          <button type="button" className="profile-photo" aria-label="Close" onClick={() => setPhoto(false)}>
            {/* eslint-disable-next-line @next/next/no-img-element */}
            <img src={user.avatar} alt={`Photo of ${user.username}`} width={440} height={440} />
          </button>
        </DialogShell>
      )}
    </section>
  );
}

function Posts({ user, isOwn }: { user: UserProfile; isOwn?: boolean }) {
  const asked = useSearchParams().get('tab');
  const tab = TABS.find(([id]) => id === asked)?.[0] ?? 'threads';
  const path = isOwn ? '/profile' : `/profile/${user.id}`;
  return (
    <>
      <nav className="tabs" aria-label={`Posts by ${user.username}`}>
        {TABS.map(([id, label]) => (
          <Link
            key={id}
            replace
            scroll={false}
            href={id === 'threads' ? path : `${path}?tab=${id}`}
            aria-current={tab === id ? 'page' : undefined}
          >
            {label}
          </Link>
        ))}
      </nav>
      {tab === 'media' ? (
        <Media user={user} isOwn={isOwn} />
      ) : (
        <List key={tab} list={tab} user={user} isOwn={isOwn} />
      )}
    </>
  );
}

const NOTHING: Record<ProfileList | 'media', { title: string; own: string; other: string }> = {
  threads: {
    title: 'Nothing here yet',
    own: 'Your posts show here. The first one can be a question.',
    other: 'has not posted yet.',
  },
  replies: { title: 'No replies yet', own: 'Your replies to other posts show here.', other: 'has not replied to a post yet.' },
  reposts: { title: 'No reposts yet', own: 'Posts you repost show here.', other: 'has not reposted anything yet.' },
  media: {
    title: 'No photos yet',
    own: 'When you post photos or video, they show here.',
    other: 'has not posted photos or video yet.',
  },
};

function Nothing({ list, user, isOwn }: { list: ProfileList | 'media'; user: UserProfile; isOwn?: boolean }) {
  const openCompose = useComposeStore((s) => s.openCompose);
  const { title, own, other } = NOTHING[list];
  return (
    <Empty icon={list === 'media' && <ImageIcon size={26} />} title={title} text={isOwn ? own : `${user.username} ${other}`}>
      {isOwn && list === 'threads' && (
        <button type="button" className="button is-solid" onClick={() => openCompose()}>
          Write a post
        </button>
      )}
    </Empty>
  );
}

function List({ list, user, isOwn }: { list: ProfileList; user: UserProfile; isOwn?: boolean }) {
  return (
    <PostList
      name={`profile-${user.id}-${list}`}
      query={useProfilePosts(user.id, list)}
      empty={<Nothing list={list} user={user} isOwn={isOwn} />}
    />
  );
}

function Media({ user, isOwn }: { user: UserProfile; isOwn?: boolean }) {
  const { data, isError, refetch, hasNextPage, isFetchingNextPage, fetchNextPage } = useProfileMedia(user.id);
  const edge = useInfiniteScroll({
    enabled: !!data && !isError,
    hasNextPage,
    isFetchingNextPage,
    onLoadMore: () => void fetchNextPage(),
  });
  const items = data?.pages.flatMap((page) => page.data).filter(({ media }) => media.length > 0) ?? [];

  if (!data && !isError) {
    return (
      <div role="status" aria-label="Loading photos" className="media-grid">
        {Array.from({ length: 9 }, (_, i) => (
          <span key={i} className="bone" style={{ aspectRatio: 1, borderRadius: 0 }} />
        ))}
      </div>
    );
  }
  return (
    <>
      {data && items.length === 0 && !hasNextPage && <Nothing list="media" user={user} isOwn={isOwn} />}
      <MediaGrid threads={items.map(({ thread_id, media }) => ({ id: thread_id, media }))} />
      <div ref={edge} />
      {isError && (
        <p role="alert" className="list-note">
          Couldn&apos;t load {data ? 'more' : 'the photos'}.{' '}
          <button type="button" className="link" onClick={() => void (data ? fetchNextPage() : refetch())}>
            Try again
          </button>
        </p>
      )}
    </>
  );
}
