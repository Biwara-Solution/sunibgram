'use client';

import dynamic from 'next/dynamic';
import Link from 'next/link';
import { useRouter, useSearchParams } from 'next/navigation';
import { useState } from 'react';
import { toast } from 'sonner';
import { CommunityEventsTab } from '@/components/community-events/CommunityEventsTab';
import { PostList } from '@/components/feed/PostList';
import { Page } from '@/components/layout/Page';
import { PostSkeletons } from '@/components/post/PostSkeleton';
import { EndlessList } from '@/components/shared/EndlessList';
import { MediaList } from '@/components/shared/MediaList';
import { PeopleLoading, PersonRow } from '@/components/shared/PersonRow';
import { Empty } from '@/components/ui/Empty';
import { AlertTriangle, Ban, ImageIcon, Link2, Lock, LogOut, MoreHorizontal, Pin, PinOff, Trash2 } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask } from '@/components/ui/Modal';
import {
  useCommunity,
  useCommunityMedia,
  useCommunityPeople,
  useCommunityPosts,
  useJoinedCommunities,
  useJoinRequests,
} from '@/hooks/useCommunities';
import { useAnswerJoinRequest, useDeleteCommunity, useJoin, useKeepOnTop, useLeaveCommunity } from '@/hooks/useCommunityMutations';
import { ApiError } from '@/lib/api';
import { copyLink } from '@/lib/copyLink';
import { errorText } from '@/lib/errorText';
import { photoSizes } from '@/lib/photo';
import type { Community, CommunitySort } from '@/lib/services/communities';
import { shortCount, timeAgo } from '@/lib/utils';
import { useComposeStore } from '@/stores/composeStore';
import { offWhile } from '@/lib/offWhile';

const CommunityForm = dynamic(() => import('./CommunityForm').then((m) => m.CommunityForm), { ssr: false });

const TABS = { top: 'Top', newest: 'Newest', events: 'Events', media: 'Media', about: 'About', requests: 'Requests' };
type Tab = keyof typeof TABS;

export function CommunityView({ id }: { id: number }) {
  const { data: community, error, refetch } = useCommunity(id > 0 ? id : undefined);
  if (community?.is_banned) {
    return (
      <Page title={community.name} back="/communities">
        <Empty icon={<Ban size={26} />} title="You can't join this community" text="An admin banned your account.">
          <Link href="/communities" className="button">
            Find another community
          </Link>
        </Empty>
      </Page>
    );
  }
  if (community) return <Open community={community} />;
  const isGone = !(id > 0) || (error instanceof ApiError && error.status === 404);
  return (
    <Page title="Community" back="/communities">
      {isGone ? (
        <Empty title="No community here" text="The link is wrong, or an admin deleted it.">
          <Link href="/communities" className="button is-solid">
            See all communities
          </Link>
        </Empty>
      ) : error ? (
        <Empty icon={<AlertTriangle size={26} />} title="Couldn't load this community">
          <button type="button" className="button is-solid" onClick={() => void refetch()}>
            Try again
          </button>
        </Empty>
      ) : (
        <>
          <div role="status" aria-label="Loading community">
            <span className="bone" style={{ height: 132, borderRadius: 0 }} />
            <div className="community-head">
              <span className="bone" style={{ width: 200, height: 26 }} />
              <span className="bone" style={{ width: 150, height: 14, marginTop: 10 }} />
              <span className="bone" style={{ height: 44, marginTop: 22, borderRadius: 8 }} />
            </div>
          </div>
          <PostSkeletons />
          {id > 0 && <PostsAhead id={id} />}
        </>
      )}
    </Page>
  );
}

// Asked for together with the community. The server refuses them for itself when they are for members only.
function PostsAhead({ id }: { id: number }) {
  const tab = useSearchParams().get('tab');
  return tab === null || tab === 'top' || tab === 'newest' ? <FirstPosts id={id} sort={tab === 'newest' ? 'latest' : 'top'} /> : null;
}

function FirstPosts({ id, sort }: { id: number; sort: CommunitySort }) {
  useCommunityPosts(id, sort);
  return null;
}

function Open({ community }: { community: Community }) {
  const isPrivate = community.visibility === 'PRIVATE';
  const options = <Options community={community} />;
  return (
    <Page title={community.name} back="/communities" extra={options} phoneExtra={options}>
      <Head community={community} />
      {isPrivate && !community.role ? (
        <Empty
          icon={<Lock size={26} />}
          title="Members only"
          text={
            community.is_requested
              ? 'An admin has your request. You get a message in Activity when they accept it.'
              : 'Ask to join. An admin will see your request in their activity.'
          }
        />
      ) : (
        <Content community={community} />
      )}
    </Page>
  );
}

function Head({ community }: { community: Community }) {
  const { community_id: id, name, description, category_name, visibility, banner_url, member_count, role } = community;
  const isPrivate = visibility === 'PRIVATE';
  const openCompose = useComposeStore((s) => s.openComposeForCommunity);
  const join = useJoin(id, isPrivate, community.is_requested);
  const [opened, setOpened] = useState<'edit' | 'leave'>();
  const members = `${shortCount(member_count)} ${member_count === 1 ? 'member' : 'members'}`;
  return (
    <section>
      {banner_url && (
        // eslint-disable-next-line @next/next/no-img-element
        <img
          src={banner_url}
          srcSet={photoSizes(banner_url)}
          sizes="(max-width: 639px) 100vw, 620px"
          alt=""
          width={640}
          height={132}
          fetchPriority="high"
          className="community-banner"
        />
      )}
      <div className="community-head">
        <h2>{name}</h2>
        <p>
          {isPrivate && <Lock size={14} />}
          <span>
            {[category_name, isPrivate ? 'private' : 'public'].filter(Boolean).join(', ')}.{' '}
            {isPrivate && !role ? (
              members
            ) : (
              <Link href={`/communities/${id}/members`} className="link">
                {members}
              </Link>
            )}
          </span>
        </p>
        {description && <p className="profile-bio">{description}</p>}
        <div className="profile-buttons">
          {role ? (
            <>
              <button type="button" className="button is-solid" onClick={() => openCompose(id, name)}>
                Post here
              </button>
              {role === 'ADMIN' ? (
                <button type="button" className="button" onClick={() => setOpened('edit')}>
                  Edit community
                </button>
              ) : (
                <button type="button" className="button" aria-label={`Joined. Leave ${name}?`} onClick={() => setOpened('leave')}>
                  Joined
                </button>
              )}
            </>
          ) : (
            <button
              type="button"
              className={community.is_requested ? 'button' : 'button is-solid'}
              {...offWhile(join.isPending)}
              onClick={() => join.mutate()}
            >
              {community.is_requested ? 'Requested. Cancel?' : isPrivate ? 'Ask to join' : 'Join community'}
            </button>
          )}
        </div>
      </div>
      {opened === 'edit' && (
        <CommunityForm community={community} onClose={() => setOpened(undefined)} onSaved={() => toast('Community saved')} />
      )}
      {opened === 'leave' && <Leave community={community} onClose={() => setOpened(undefined)} />}
    </section>
  );
}

function Leave({ community, onClose }: { community: Community; onClose: () => void }) {
  const { community_id: id, name, visibility } = community;
  const router = useRouter();
  const leave = useLeaveCommunity(community);
  if (leave.error instanceof ApiError && leave.error.message === 'you are the only admin') {
    return (
      <Ask
        title="Choose a new admin first"
        text="You are the only admin. Pick someone, then you can leave."
        ok="Choose an admin"
        onOk={() => router.push(`/communities/${id}/members`)}
        onClose={onClose}
      />
    );
  }
  return (
    <Ask
      danger
      title={`Leave ${name}?`}
      text={visibility === 'PRIVATE' ? 'To come back you have to ask an admin again.' : 'You can join again any time.'}
      ok="Leave"
      busy={leave.isPending}
      error={leave.isError ? errorText(leave.error, "Couldn't leave. Try again.") : undefined}
      onOk={() => leave.mutate(undefined, { onSuccess: onClose })}
      onClose={onClose}
    />
  );
}

function Options({ community }: { community: Community }) {
  const { community_id: id, name, role } = community;
  const router = useRouter();
  const [asking, setAsking] = useState<'leave' | 'delete'>();
  const keep = useKeepOnTop(id);
  const remove = useDeleteCommunity(id);
  const isOnTop = !!useJoinedCommunities().data?.find((c) => c.community_id === id)?.is_pinned;
  const close = () => setAsking(undefined);
  return (
    <>
      <Menu
        label="Community options"
        trigger={(props) => (
          <button {...props} className="icon-button" aria-label="Community options">
            <MoreHorizontal size={22} />
          </button>
        )}
      >
        {role && (
          <MenuItem icon={isOnTop ? <PinOff size={19} /> : <Pin size={19} />} onSelect={() => keep.mutate(!isOnTop)}>
            {isOnTop ? 'Take off the top' : 'Keep on top of my list'}
          </MenuItem>
        )}
        <MenuItem icon={<Link2 size={19} />} onSelect={() => copyLink(`/communities/${id}`)}>
          Copy link
        </MenuItem>
        {role && (
          <>
            <hr />
            {/* The last person cannot leave a community empty, only delete it. */}
            {(role !== 'ADMIN' || community.member_count > 1) && (
              <MenuItem danger icon={<LogOut size={19} />} onSelect={() => setAsking('leave')}>
                Leave community
              </MenuItem>
            )}
            {role === 'ADMIN' && (
              <MenuItem danger icon={<Trash2 size={19} />} onSelect={() => setAsking('delete')}>
                Delete community
              </MenuItem>
            )}
          </>
        )}
      </Menu>
      {asking === 'leave' && <Leave community={community} onClose={close} />}
      {asking === 'delete' && (
        <Ask
          danger
          title={`Delete ${name}?`}
          text="All posts and events in it are deleted for everyone. You cannot undo this."
          ok="Delete community"
          typeToConfirm={name}
          busy={remove.isPending}
          error={remove.isError ? errorText(remove.error, "Couldn't delete it. Try again.") : undefined}
          onOk={() =>
            remove.mutate(undefined, {
              onSuccess: () => {
                toast('Community deleted');
                router.replace('/communities');
              },
            })
          }
          onClose={close}
        />
      )}
    </>
  );
}

function Content({ community }: { community: Community }) {
  const { community_id: id, name, role, visibility } = community;
  const isAdmin = role === 'ADMIN';
  const hasRequests = isAdmin && visibility === 'PRIVATE';
  const requests = useJoinRequests(id, hasRequests).data?.length ?? 0;
  const tabs = (Object.keys(TABS) as Tab[]).filter((tab) => tab !== 'requests' || hasRequests);
  const asked = useSearchParams().get('tab');
  const tab = tabs.find((other) => other === asked) ?? 'top';
  return (
    <>
      <nav className="tabs" aria-label={name}>
        {tabs.map((other) => (
          <Link
            key={other}
            replace
            scroll={false}
            href={other === 'top' ? `/communities/${id}` : `/communities/${id}?tab=${other}`}
            aria-current={tab === other ? 'page' : undefined}
          >
            {TABS[other]}
            {other === 'requests' && requests > 0 && <span className="count-badge">{requests}</span>}
          </Link>
        ))}
      </nav>
      {(tab === 'top' || tab === 'newest') && <Posts key={tab} community={community} sort={tab === 'top' ? 'top' : 'latest'} />}
      {tab === 'events' && <CommunityEventsTab community={community} isAdmin={isAdmin} />}
      {tab === 'media' && <Media id={id} />}
      {tab === 'about' && <About community={community} />}
      {tab === 'requests' && <Requests id={id} />}
    </>
  );
}

function Posts({ community, sort }: { community: Community; sort: CommunitySort }) {
  const { community_id: id, name, role, visibility } = community;
  const openCompose = useComposeStore((s) => s.openComposeForCommunity);
  return (
    <PostList
      name={`community-${id}-${sort}`}
      seenIn="other"
      query={useCommunityPosts(id, sort)}
      card={{ inCommunity: true, communityAdmin: role === 'ADMIN' ? visibility : undefined }}
      empty={
        <Empty title="No posts yet" text={role ? 'Write the first one. A question works better than a welcome.' : 'Join, and write the first one.'}>
          {role && (
            <button type="button" className="button is-solid" onClick={() => openCompose(id, name)}>
              Post here
            </button>
          )}
        </Empty>
      }
    />
  );
}

function Media({ id }: { id: number }) {
  return (
    <MediaList
      query={useCommunityMedia(id)}
      empty={<Empty icon={<ImageIcon size={26} />} title="No photos yet" text="Photos and videos from posts here show in this tab." />}
    />
  );
}

function About({ community }: { community: Community }) {
  const admins = useCommunityPeople(community.community_id, 'ADMIN');
  return (
    <>
      {!!community.rules?.length && (
        <section className="community-rules">
          <h2>Rules</h2>
          <ol>
            {community.rules.map((rule) => (
              <li key={rule.id}>{rule.text}</li>
            ))}
          </ol>
        </section>
      )}
      <h2 className="search-title">Admins</h2>
      <EndlessList
        query={admins}
        className="people"
        id={(person) => person.user_id}
        row={(person) => (
          <PersonRow
            userId={person.user_id}
            username={person.username}
            avatarUrl={person.avatar_url}
            faculty={person.faculty}
            isFollowing={person.is_following}
            text="Admin"
          />
        )}
        empty={null}
      />
    </>
  );
}

function Requests({ id }: { id: number }) {
  const { data: people, isError, refetch } = useJoinRequests(id, true);
  const answer = useAnswerJoinRequest(id);
  if (!people) {
    if (!isError) return <PeopleLoading />;
    return (
      <Empty icon={<AlertTriangle size={26} />} title="Couldn't load the requests">
        <button type="button" className="button is-solid" onClick={() => void refetch()}>
          Try again
        </button>
      </Empty>
    );
  }
  if (people.length === 0) return <Empty title="No requests" text="People who ask to join show here and in your Activity." />;
  return (
    <ul className="people">
      {people.map((person) => (
        <li key={person.user_id}>
          <PersonRow
            userId={person.user_id}
            username={person.username}
            avatarUrl={person.avatar_url}
            faculty={person.faculty}
            isFollowing={false}
            text={`Asked ${timeAgo(person.created_at)}`}
            action={
              <>
                <button
                  type="button"
                  className="button is-solid is-small"
                  aria-label={`Accept ${person.username}`}
                  onClick={() => answer.mutate({ person, accept: true })}
                >
                  Accept
                </button>
                <button
                  type="button"
                  className="button is-small"
                  aria-label={`Decline ${person.username}`}
                  onClick={() => answer.mutate({ person, accept: false })}
                >
                  Decline
                </button>
              </>
            }
          />
        </li>
      ))}
    </ul>
  );
}
