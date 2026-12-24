<script lang="ts">
  import { goto } from '$app/navigation';
  import { toast } from 'svelte-sonner';
  import EventFact from '#lib/features/events/EventFact.svelte';
  import EventTop from '#lib/features/events/EventTop.svelte';
  import PersonLink from '#lib/features/events/PersonLink.svelte';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import { copyLink } from '#lib/ui/link/copyLink.ts';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { dayMonth, isOver } from '#lib/features/events/eventTime.ts';
  import { useCommunity } from '#lib/features/communities/show-community/useCommunity.svelte.ts';
  import { useDeleteCommunityEvent } from '#lib/features/community-events/save-event/useSaveEvent.svelte.ts';
  import type { CommunityEvent } from '#lib/features/community-events/event.ts';
  import Comments from '#lib/features/community-events/comment/Comments.svelte';
  import Reactions from '#lib/features/community-events/react/Reactions.svelte';

  let { event }: { event: CommunityEvent } = $props();
  const { id, community_id: communityId, title, created_by: maker, invitees, is_admin: isAdmin } = $derived(event);
  const communityResult = useCommunity(() => communityId);
  const { data: community } = $derived(communityResult);
  const remove = useDeleteCommunityEvent(() => event);
  let opened = $state<'edit' | 'people' | 'delete'>();
  const close = () => (opened = undefined);
  const home = $derived(`/communities/${communityId}?tab=events`);
</script>

{#snippet options()}<Menu label="Event options">
    {#snippet trigger(props)}
      <button {...props} class="icon-button" aria-label="Event options">
        <Icon name="MoreHorizontal" size={22} />
      </button>
    {/snippet}
    {#if isAdmin && community}
      <MenuItem icon="Pencil" onSelect={() => (opened = 'edit')}>Edit event</MenuItem>
    {/if}
    <MenuItem icon="Link2" onSelect={() => copyLink(`/community-events/${id}`)}>Copy link</MenuItem>
    {#if isAdmin}
      <hr />
      <MenuItem danger icon="Trash2" onSelect={() => (opened = 'delete')}>Delete event</MenuItem>
    {/if}
  </Menu>{/snippet}

<Page title="Event" back={home} extra={options} phoneExtra={options}>
  <EventTop {event}>
    {#snippet by()}
      {#if community}<a href={home} class="link">{community.name}</a>, by{/if}
      <PersonLink id={maker.user_id} name={maker.username} />
    {/snippet}{#snippet notice()}
      {#if isOver(event.end_time)}
        <div class="event-notice">
          <p>This event ended on {dayMonth(event.end_time)}. You can still write comments.</p>
        </div>
      {/if}
    {/snippet}{#snippet facts()}
      <EventFact
        icon="Users"
        title={invitees.length === 0 ? 'No one is invited yet' : `${invitees.length} invited`}
      >
        {#snippet text()}
          {#if invitees.length === 0}
            Only admins see this event
          {:else}
            <span class="is-two-lines">{invitees.map((p) => p.username).join(', ')}</span>
          {/if}
        {/snippet}{#snippet action()}
          {#if invitees.length > 0}
            <button
              type="button"
              class="button is-small"
              aria-label="See who is invited"
              onclick={() => (opened = 'people')}
            >
              See all
            </button>
          {/if}
        {/snippet}
      </EventFact>
    {/snippet}
    <Reactions {event} />
  </EventTop>
  <Comments {event} />
  {#if opened === 'edit' && community}
    {#await import('#lib/features/community-events/save-event/CommunityEventForm.svelte') then { default: CommunityEventForm }}
      <CommunityEventForm {community} {event} onSaved={() => toast('Event saved')} onClose={close} />
    {/await}
  {/if}
  {#if opened === 'people'}
    <Modal title="Invited" width={460} onClose={close}>
      <ul class="people">
        {#each invitees as person (person.user_id)}
          <li class="person-row">
            <Avatar username={person.username} avatarUrl={person.avatar_url} size={36} />
            <div>
              <p>
                <a href={`/profile/${person.user_id}`} class="link truncate">
                  {person.username}
                </a>
              </p>
              <p class="truncate">{person.name}</p>
            </div>
          </li>
        {/each}
      </ul>
    </Modal>
  {/if}
  {#if opened === 'delete'}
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
            void goto(home, { replace: true });
          },
        })}
      onClose={close}
    />
  {/if}
</Page>
