<script lang="ts">
  import { toast } from 'svelte-sonner';
  import Page from '#lib/components/layout/Page.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Menu from '#lib/components/ui/Menu.svelte';
  import MenuItem from '#lib/components/ui/MenuItem.svelte';
  import { copyLink } from '#lib/copyLink.ts';
  import { isOver } from '#lib/eventTime.ts';
  import type { EventDetail } from '#lib/services/events.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';
  import Delete from './Delete.svelte';
  import EventFact from './EventFact.svelte';
  import EventTop from './EventTop.svelte';
  import JoinButton from './JoinButton.svelte';
  import Notice from './Notice.svelte';
  import PersonLink from './PersonLink.svelte';
  import Talk from './Talk.svelte';

  let { event }: { event: EventDetail } = $props();
  const { id, status, type, organiser, going_count: going = 0 } = $derived(event);
  let opened = $state<'edit' | 'invite' | 'delete'>();
  const isMine = $derived(auth.user?.id === organiser.user_id);
  const over = $derived(isOver(event.end_time));
  const isOpen = $derived(status === 'approved' && !over);
  const canEdit = $derived(isMine && !over && status !== 'declined' && status !== 'cancelled');
  const campus = $derived(event.audience.map((c) => (c.is_all_regions ? 'All campuses' : c.name)).join(', '));
  const close = () => (opened = undefined);
</script>

{#snippet options()}<Menu label="Event options">
    {#snippet trigger(props)}
      <button {...props} class="icon-button" aria-label="Event options">
        <Icon name="MoreHorizontal" size={22} />
      </button>
    {/snippet}
    {#if canEdit}
      <MenuItem icon="Pencil" onSelect={() => (opened = 'edit')}>Edit event</MenuItem>
    {/if}
    <MenuItem icon="Link2" onSelect={() => copyLink(`/events/${id}`)}>Copy link</MenuItem>
    {#if isMine}
      <hr />
      <MenuItem danger icon="Trash2" onSelect={() => (opened = 'delete')}>Delete event</MenuItem>
    {/if}
  </Menu>{/snippet}

<Page title="Event" back="/events" extra={options} phoneExtra={options}>
  <EventTop {event} {campus} docs={event.docs}>
    {#snippet by()}
      {type === 'official' ? 'Official' : 'Unofficial'} event by
      <PersonLink id={organiser.user_id} name={organiser.username} />
    {/snippet}{#snippet notice()}
      <Notice {event} onEdit={() => (opened = 'edit')} />
    {/snippet}{#snippet facts()}
      {#if isMine && status === 'approved'}
        <EventFact
          icon="Users"
          title={`${going} ${going === 1 ? 'person' : 'people'} going`}
          text="Only you see this number"
        />
      {/if}
    {/snippet}
    {#if isOpen}
      <div class="profile-buttons">
        {#if !isMine}
          <JoinButton {event} label="Join event" />
        {/if}
        <button type="button" class={isMine ? 'button is-solid' : 'button'} onclick={() => (opened = 'invite')}>
          Invite people
        </button>
        {#if isMine}
          <button type="button" class="button" onclick={() => (opened = 'edit')}>Edit event</button>
        {/if}
      </div>
    {/if}
  </EventTop>
  {#if status === 'approved'}
    <Talk {event} {isMine} />
  {/if}
  {#if opened === 'edit'}
    {#await import('./EventForm.svelte') then { default: EventForm }}
      <EventForm
        {event}
        onSaved={(saved) => toast(saved.status === 'pending' ? 'Sent to an admin' : 'Event saved')}
        onClose={close}
      />
    {/await}
  {/if}
  {#if opened === 'invite'}
    {#await import('./InviteWindow.svelte') then { default: InviteWindow }}
      <InviteWindow {event} onClose={close} />
    {/await}
  {/if}
  {#if opened === 'delete'}
    <Delete {event} onClose={close} />
  {/if}
</Page>
