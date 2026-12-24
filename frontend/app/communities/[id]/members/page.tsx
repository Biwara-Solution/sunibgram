'use client';

import Link from 'next/link';
import { useParams, useRouter, useSearchParams } from 'next/navigation';
import { Suspense, useState } from 'react';
import { toast } from 'sonner';
import { AskBan, BannedPeople } from '@/components/community/BannedPeople';
import { Page } from '@/components/layout/Page';
import { EndlessList } from '@/components/shared/EndlessList';
import { PersonRow } from '@/components/shared/PersonRow';
import { Empty } from '@/components/ui/Empty';
import { Ban, Lock, MoreHorizontal, Search, ShieldCheck, User, UserX } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask } from '@/components/ui/Modal';
import { useCommunity, useCommunityPeople } from '@/hooks/useCommunities';
import { useChangeMember } from '@/hooks/useCommunityMutations';
import { useDebouncedValue } from '@/hooks/useSearchShareUsers';
import { ApiError } from '@/lib/api';
import { errorText } from '@/lib/errorText';
import type { CommunityPerson, CommunityRole } from '@/lib/services/communities';
import { useAuthStore } from '@/stores/authStore';

const TABS: { id: string; label: string; role?: CommunityRole }[] = [
  { id: 'everyone', label: 'Everyone' },
  { id: 'members', label: 'Members', role: 'MEMBER' },
  { id: 'admins', label: 'Admins', role: 'ADMIN' },
];
const BANNED = { id: 'banned', label: 'Banned', role: undefined };

function Members() {
  const id = Number(useParams<{ id: string }>().id);
  const asked = useSearchParams().get('tab');
  const [text, setText] = useState('');
  const q = useDebouncedValue(text.trim(), 250);
  const { data: community } = useCommunity(id);
  const isAdmin = community?.role === 'ADMIN';
  // Until the community is there, a link to the banned people keeps its tab.
  const tabs = isAdmin || (!community && asked === BANNED.id) ? [...TABS, BANNED] : TABS;
  const tab = tabs.find((other) => other.id === asked) ?? TABS[0];
  const query = useCommunityPeople(id, tab.role, q);
  const path = `/communities/${id}/members`;

  if (query.error instanceof ApiError && [403, 404].includes(query.error.status)) {
    const isClosed = query.error.status === 403;
    return (
      <Page title="Members" back={`/communities/${id}`}>
        <Empty
          icon={isClosed && <Lock size={26} />}
          title={isClosed ? 'Members only' : 'No community here'}
          text={isClosed ? 'Only members see who is in a private community.' : 'The link is wrong, or an admin deleted it.'}
        >
          <Link href={isClosed ? `/communities/${id}` : '/communities'} className="button is-solid">
            {isClosed ? 'See the community' : 'See all communities'}
          </Link>
        </Empty>
      </Page>
    );
  }

  return (
    <Page title="Members" back={`/communities/${id}`}>
      <nav className="tabs" aria-label="Members">
        {tabs.map((other) => (
          <Link
            key={other.id}
            replace
            scroll={false}
            href={other === TABS[0] ? path : `${path}?tab=${other.id}`}
            aria-current={tab === other ? 'page' : undefined}
          >
            {other.label}
          </Link>
        ))}
      </nav>
      {tab === BANNED ? (
        <BannedPeople communityId={id} enabled={isAdmin} />
      ) : (
        <>
          <div className="search-form">
            <label className="search-field">
              <Search size={20} />
              <input
                value={text}
                inputMode="search"
                aria-label="Search members"
                placeholder="Search by name or username"
                autoComplete="off"
                autoCapitalize="none"
                maxLength={50}
                onChange={(e) => setText(e.target.value)}
              />
            </label>
          </div>
          <EndlessList
            query={query}
            className="people"
            id={(person) => person.user_id}
            row={(person) => <Member person={person} communityId={id} communityName={community?.name ?? 'the community'} />}
            empty={
              q ? (
                <Empty title={`Nobody found for "${q}"`} text="Check the spelling, or try a shorter name." />
              ) : (
                <Empty title={tab.role === 'MEMBER' ? 'Only admins so far' : 'Nobody here'} text="New members show here when they join." />
              )
            }
          />
        </>
      )}
    </Page>
  );
}

interface MemberProps {
  person: CommunityPerson;
  communityId: number;
  communityName: string;
}

function Member({ person, communityId, communityName }: MemberProps) {
  const { user_id: userId, username, role, can_manage } = person;
  const router = useRouter();
  const isMe = useAuthStore((s) => s.user?.id) === userId;
  const change = useChangeMember(communityId);
  const [asking, setAsking] = useState<'promote' | 'demote' | 'remove' | 'ban'>();
  const isAdmin = role === 'ADMIN';
  const canStepDown = isMe && isAdmin;

  const questions = {
    promote: {
      title: `Make ${username} an admin?`,
      text: 'They can accept people, pin and remove posts. You stay an admin too.',
      ok: 'Make admin',
      done: `${username} is an admin now`,
      to: 'ADMIN',
    },
    demote: {
      title: isMe ? 'Stop being an admin?' : `Take the admin role from ${username}?`,
      text: isMe ? 'You stay a member. Another admin can make you one again.' : 'They stay a member.',
      ok: isMe ? 'Stop being an admin' : 'Take the role',
      done: isMe ? 'You are a member now' : `${username} is a member now`,
      to: 'MEMBER',
    },
    remove: {
      title: `Remove ${username}?`,
      text: `They leave ${communityName}. They can join again later.`,
      ok: 'Remove',
      done: `${username} removed`,
      to: undefined,
    },
  } as const;
  // An admin cannot be banned, so that question comes first.
  const questionBeforeBan = {
    ...questions.demote,
    title: 'Take the admin role first',
    text: `${username} is an admin. You can ban them after that.`,
  };
  const question = asking === 'ban' ? isAdmin && questionBeforeBan : asking && questions[asking];
  const ask = (what: typeof asking) => {
    change.reset();
    setAsking(what);
  };

  const menu = (can_manage || canStepDown) && (
    <Menu
      label={username}
      style={{ flex: 'none' }}
      trigger={(props) => (
        <button {...props} className="icon-button" aria-label={`Options for ${username}`}>
          <MoreHorizontal size={20} />
        </button>
      )}
    >
      {can_manage && !isAdmin && (
        <MenuItem icon={<ShieldCheck size={19} />} onSelect={() => ask('promote')}>
          Make admin
        </MenuItem>
      )}
      {isAdmin && (
        <MenuItem icon={<ShieldCheck size={19} />} onSelect={() => ask('demote')}>
          {isMe ? 'Stop being an admin' : 'Take the admin role'}
        </MenuItem>
      )}
      <MenuItem icon={<User size={19} />} onSelect={() => router.push(`/profile/${userId}`)}>
        View profile
      </MenuItem>
      {can_manage && (
        <>
          <hr />
          <MenuItem danger icon={<UserX size={19} />} onSelect={() => ask('remove')}>
            Remove
          </MenuItem>
          <MenuItem danger icon={<Ban size={19} />} onSelect={() => ask('ban')}>
            Ban
          </MenuItem>
        </>
      )}
    </Menu>
  );

  return (
    <>
      <PersonRow
        userId={userId}
        username={username}
        avatarUrl={person.avatar_url}
        faculty={person.faculty}
        isFollowing={person.is_following}
        text={`${isAdmin ? 'Admin' : 'Member'}${isMe ? ', you' : ''}`}
        action={menu || undefined}
      />
      {asking === 'ban' && !isAdmin && (
        <AskBan communityId={communityId} userId={userId} username={username} onClose={() => setAsking(undefined)} />
      )}
      {question && (
        <Ask
          danger={asking !== 'promote'}
          title={question.title}
          text={question.text}
          ok={question.ok}
          busy={change.isPending}
          error={change.isError ? errorText(change.error, "Couldn't save this. Try again.") : undefined}
          onOk={() =>
            change.mutate(
              { userId, role: question.to },
              {
                onSuccess: () => {
                  setAsking(undefined);
                  toast(question.done);
                },
              },
            )
          }
          onClose={() => setAsking(undefined)}
        />
      )}
    </>
  );
}

export default function MembersPage() {
  return (
    <Suspense>
      <Members />
    </Suspense>
  );
}
