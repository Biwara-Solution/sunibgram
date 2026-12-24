'use client';

import dynamic from 'next/dynamic';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { toast } from 'sonner';
import { EventFact, EventPageLoading, EventTop, PersonLink } from '@/components/events/EventTop';
import { Page } from '@/components/layout/Page';
import { Avatar } from '@/components/shared/Avatar';
import { AlertTriangle, Link2, Lock, MoreHorizontal, Pencil, Trash2, Users } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask, Modal } from '@/components/ui/Modal';
import { useCommunity } from '@/hooks/useCommunities';
import { useCommunityEvent, useDeleteCommunityEvent, useReactToCommunityEvent } from '@/hooks/useCommunityEvents';
import { ApiError } from '@/lib/api';
import { copyLink } from '@/lib/copyLink';
import { errorText } from '@/lib/errorText';
import { dayMonth, isOver } from '@/lib/eventTime';
import type { CommunityEvent } from '@/lib/services/communityEvents';
import { Comments } from './Comments';
import { offWhile } from '@/lib/offWhile';

const CommunityEventForm = dynamic(() => import('./CommunityEventForm').then((m) => m.CommunityEventForm), { ssr: false });

const REACTIONS = ['👍', '❤️', '🎉', '😂', '😮', '😢'];

export function CommunityEventView({ id }: { id: number }) {
  const { data: event, error, refetch } = useCommunityEvent(id);
  if (event) return <Open event={event} />;
  const status = error instanceof ApiError ? error.status : undefined;
  return (
    <Page title="Event" back="/communities">
      {!(id > 0) || status === 404 || status === 400 ? (
        <Empty title="No event here" text="The link is wrong, or an admin deleted it.">
          <Link href="/communities" className="button is-solid">
            See your communities
          </Link>
        </Empty>
      ) : status === 403 ? (
        <Empty icon={<Lock size={26} />} title="For invited people" text="Ask an admin of the community to invite you." />
      ) : error ? (
        <Empty icon={<AlertTriangle size={26} />} title="Couldn't load this event">
          <button type="button" className="button is-solid" onClick={() => void refetch()}>
            Try again
          </button>
        </Empty>
      ) : (
        <EventPageLoading />
      )}
    </Page>
  );
}

function Open({ event }: { event: CommunityEvent }) {
  const { id, community_id: communityId, title, created_by: by, invitees, is_admin: isAdmin } = event;
  const router = useRouter();
  const { data: community } = useCommunity(communityId);
  const remove = useDeleteCommunityEvent(event);
  const [opened, setOpened] = useState<'edit' | 'people' | 'delete'>();
  const close = () => setOpened(undefined);
  const home = `/communities/${communityId}?tab=events`;

  const options = (
    <Menu
      label="Event options"
      trigger={(props) => (
        <button {...props} className="icon-button" aria-label="Event options">
          <MoreHorizontal size={22} />
        </button>
      )}
    >
      {isAdmin && community && (
        <MenuItem icon={<Pencil size={19} />} onSelect={() => setOpened('edit')}>
          Edit event
        </MenuItem>
      )}
      <MenuItem icon={<Link2 size={19} />} onSelect={() => copyLink(`/community-events/${id}`)}>
        Copy link
      </MenuItem>
      {isAdmin && (
        <>
          <hr />
          <MenuItem danger icon={<Trash2 size={19} />} onSelect={() => setOpened('delete')}>
            Delete event
          </MenuItem>
        </>
      )}
    </Menu>
  );

  return (
    <Page title="Event" back={home} extra={options} phoneExtra={options}>
      <EventTop
        event={event}
        by={
          <>
            {community && (
              <>
                <Link href={home} className="link">
                  {community.name}
                </Link>
                , by{' '}
              </>
            )}
            <PersonLink id={by.user_id} name={by.username} />
          </>
        }
        notice={
          isOver(event.end_time) && (
            <div className="event-notice">
              <p>This event ended on {dayMonth(event.end_time)}. You can still write comments.</p>
            </div>
          )
        }
        facts={
          <EventFact
            icon={<Users size={20} />}
            title={invitees.length === 0 ? 'No one is invited yet' : `${invitees.length} invited`}
            text={invitees.length === 0 ? 'Only admins see this event' : <span className="is-two-lines">{invitees.map((p) => p.username).join(', ')}</span>}
            action={
              invitees.length > 0 && (
                <button type="button" className="button is-small" aria-label="See who is invited" onClick={() => setOpened('people')}>
                  See all
                </button>
              )
            }
          />
        }
      >
        <Reactions event={event} />
      </EventTop>
      <Comments event={event} />
      {opened === 'edit' && community && (
        <CommunityEventForm community={community} event={event} onSaved={() => toast('Event saved')} onClose={close} />
      )}
      {opened === 'people' && (
        <Modal title="Invited" width={460} onClose={close}>
          <ul className="people">
            {invitees.map((person) => (
              <li key={person.user_id} className="person-row">
                <Avatar username={person.username} avatarUrl={person.avatar_url} size={36} />
                <div>
                  <p>
                    <Link href={`/profile/${person.user_id}`} className="link truncate">
                      {person.username}
                    </Link>
                  </p>
                  <p className="truncate">{person.name}</p>
                </div>
              </li>
            ))}
          </ul>
        </Modal>
      )}
      {opened === 'delete' && (
        <Ask
          danger
          title={`Delete ${title}?`}
          text="Its comments are deleted too. You cannot undo this."
          ok="Delete event"
          busy={remove.isPending}
          error={remove.isError ? errorText(remove.error, "Couldn't delete it. Try again.") : undefined}
          onOk={() =>
            remove.mutate(undefined, {
              onSuccess: () => {
                toast('Event deleted');
                router.replace(home);
              },
            })
          }
          onClose={close}
        />
      )}
    </Page>
  );
}

function Reactions({ event }: { event: CommunityEvent }) {
  const react = useReactToCommunityEvent(event);
  const counts = new Map(event.reaction_summary.map((r) => [r.emoji, r.count]));
  return (
    <div className="event-reactions" role="group" aria-label="Reactions">
      {[...new Set([...REACTIONS, ...counts.keys()])].map((emoji) => {
        const count = counts.get(emoji) ?? 0;
        const isMine = event.my_reaction === emoji;
        return (
          <button
            key={emoji}
            type="button"
            aria-pressed={isMine}
            aria-label={`${emoji} ${count}`}
            title={isMine ? 'Take your reaction back' : 'React'}
            {...offWhile(react.isPending)}
            onClick={() => react.mutate(emoji)}
          >
            {emoji}
            {count > 0 && <span>{count}</span>}
          </button>
        );
      })}
    </div>
  );
}
