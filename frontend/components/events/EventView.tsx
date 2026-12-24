'use client';

import dynamic from 'next/dynamic';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { toast } from 'sonner';
import { PostList } from '@/components/feed/PostList';
import { Page } from '@/components/layout/Page';
import { AlertTriangle, Link2, MoreHorizontal, Pencil, Trash2, Users } from '@/components/ui/icons';
import { Empty } from '@/components/ui/Empty';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { Ask } from '@/components/ui/Modal';
import { useDeleteEvent, useEvent, useEventPosts } from '@/hooks/useEvents';
import { ApiError } from '@/lib/api';
import { copyLink } from '@/lib/copyLink';
import { errorText } from '@/lib/errorText';
import { dayMonth, isOver } from '@/lib/eventTime';
import type { EventDetail } from '@/lib/services/events';
import { useAuthStore } from '@/stores/authStore';
import { useComposeStore } from '@/stores/composeStore';
import { EventFact, EventPageLoading, EventTop, PersonLink } from './EventTop';
import { JoinButton } from './JoinButton';

const EventForm = dynamic(() => import('./EventForm').then((m) => m.EventForm), { ssr: false });
const InviteWindow = dynamic(() => import('./InviteWindow').then((m) => m.InviteWindow), { ssr: false });

export function EventView({ id }: { id: string }) {
  const { data: event, error, refetch } = useEvent(id);
  if (event) return <Open event={event} />;
  // An address with letters in it that make no id is a wrong link as well.
  const isGone = error instanceof ApiError && (error.status === 404 || error.status === 400);
  return (
    <Page title="Event" back="/events">
      {isGone ? (
        <Empty title="No event here" text="The link is wrong, or the organiser deleted it.">
          <Link href="/events" className="button is-solid">
            See all events
          </Link>
        </Empty>
      ) : error ? (
        <Empty icon={<AlertTriangle size={26} />} title="Couldn't load this event">
          <button type="button" className="button is-solid" onClick={() => void refetch()}>
            Try again
          </button>
        </Empty>
      ) : (
        <>
          <EventPageLoading />
          <PostsAhead id={id} />
        </>
      )}
    </Page>
  );
}

// Asked for together with the event. The server refuses them for itself.
function PostsAhead({ id }: { id: string }) {
  useEventPosts(id);
  return null;
}

function Open({ event }: { event: EventDetail }) {
  const { id, status, type, organiser, going_count: going = 0 } = event;
  const [opened, setOpened] = useState<'edit' | 'invite' | 'delete'>();
  const isMine = useAuthStore((s) => s.user?.id) === organiser.user_id;
  const over = isOver(event.end_time);
  const isOpen = status === 'approved' && !over;
  const canEdit = isMine && !over && status !== 'declined' && status !== 'cancelled';
  const campus = event.audience.map((c) => (c.is_all_regions ? 'All campuses' : c.name)).join(', ');
  const close = () => setOpened(undefined);

  const options = (
    <Menu
      label="Event options"
      trigger={(props) => (
        <button {...props} className="icon-button" aria-label="Event options">
          <MoreHorizontal size={22} />
        </button>
      )}
    >
      {canEdit && (
        <MenuItem icon={<Pencil size={19} />} onSelect={() => setOpened('edit')}>
          Edit event
        </MenuItem>
      )}
      <MenuItem icon={<Link2 size={19} />} onSelect={() => copyLink(`/events/${id}`)}>
        Copy link
      </MenuItem>
      {isMine && (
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
    <Page title="Event" back="/events" extra={options} phoneExtra={options}>
      <EventTop
        event={event}
        campus={campus}
        docs={event.docs}
        by={
          <>
            {type === 'official' ? 'Official' : 'Unofficial'} event by{' '}
            <PersonLink id={organiser.user_id} name={organiser.username} />
          </>
        }
        notice={<Notice event={event} onEdit={() => setOpened('edit')} />}
        facts={
          isMine &&
          status === 'approved' && (
            <EventFact icon={<Users size={20} />} title={`${going} ${going === 1 ? 'person' : 'people'} going`} text="Only you see this number" />
          )
        }
      >
        {isOpen && (
          <div className="profile-buttons">
            {!isMine && <JoinButton event={event} label="Join event" />}
            <button type="button" className={isMine ? 'button is-solid' : 'button'} onClick={() => setOpened('invite')}>
              Invite people
            </button>
            {isMine && (
              <button type="button" className="button" onClick={() => setOpened('edit')}>
                Edit event
              </button>
            )}
          </div>
        )}
      </EventTop>
      {status === 'approved' && <Talk event={event} isMine={isMine} />}
      {opened === 'edit' && (
        <EventForm event={event} onSaved={(saved) => toast(saved.status === 'pending' ? 'Sent to an admin' : 'Event saved')} onClose={close} />
      )}
      {opened === 'invite' && <InviteWindow event={event} onClose={close} />}
      {opened === 'delete' && <Delete event={event} onClose={close} />}
    </Page>
  );
}

/** Where the event stands, when it is not simply open. */
function Notice({ event, onEdit }: { event: EventDetail; onEdit: () => void }) {
  const { status, review_note: note, end_time: end } = event;
  if (status === 'pending') {
    return (
      <div className="event-notice">
        <b>Waiting for review</b>
        <p>An admin will look at it. You can still edit it.</p>
      </div>
    );
  }
  if (status === 'revision') {
    return (
      <div className="event-notice">
        <b>Changes needed</b>
        <p>{note || 'An admin asked for changes.'}</p>
        {!isOver(end) && (
          <button type="button" className="button is-small" onClick={onEdit}>
            Edit and send again
          </button>
        )}
      </div>
    );
  }
  if (status === 'declined') {
    return (
      <div className="event-notice">
        <b className="is-bad">Declined</b>
        <p>{note || 'An admin declined this event.'}</p>
      </div>
    );
  }
  if (status === 'cancelled') {
    return (
      <div className="event-notice">
        <b className="is-bad">Cancelled by the organiser</b>
        <p>It will not take place.</p>
      </div>
    );
  }
  if (!isOver(end)) return null;
  return (
    <div className="event-notice">
      <p>This event ended on {dayMonth(end)}. You can still read and reply to posts about it.</p>
    </div>
  );
}

function Delete({ event, onClose }: { event: EventDetail; onClose: () => void }) {
  const router = useRouter();
  const remove = useDeleteEvent(event.id);
  const tellsPeople = event.status === 'approved' && !isOver(event.end_time) && !!event.going_count;
  return (
    <Ask
      danger
      title={`Delete ${event.title}?`}
      text={tellsPeople ? 'Everyone who joined gets a notice. You cannot undo this.' : 'You cannot undo this.'}
      ok="Delete event"
      busy={remove.isPending}
      error={remove.isError ? errorText(remove.error, "Couldn't delete it. Try again.") : undefined}
      onOk={() =>
        remove.mutate(undefined, {
          onSuccess: () => {
            toast('Event deleted');
            router.replace('/events');
          },
        })
      }
      onClose={onClose}
    />
  );
}

function Talk({ event, isMine }: { event: EventDetail; isMine: boolean }) {
  const { id, title, is_joined: isJoined } = event;
  const openCompose = useComposeStore((s) => s.openComposeForEvent);
  const canPost = isMine || isJoined;
  const write = (className: string) => (
    <button type="button" className={className} onClick={() => openCompose(id, title)}>
      Write a post
    </button>
  );
  const query = useEventPosts(id);
  const hasPosts = !!query.data?.pages[0].data.length;
  return (
    <section>
      <header className="search-title">
        <h2>Talk about it</h2>
        {canPost && hasPosts && write('button is-small')}
      </header>
      <PostList
        name={`event-${id}`}
        seenIn="other"
        query={query}
        card={{ inEvent: true, eventOrganiser: isMine }}
        empty={
          <Empty title="No posts yet" text={canPost ? 'Ask or tell something about this event.' : 'People who join can write about it.'}>
            {canPost && write('button is-solid')}
          </Empty>
        }
      />
    </section>
  );
}
