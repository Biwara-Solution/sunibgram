<script lang="ts">
  import { untrack } from 'svelte';
  import PickPeople from '#lib/components/chat/PickPeople.svelte';
  import type { Person } from '#lib/components/chat/pickPeople.ts';
  import EventWindow from '#lib/components/events/EventWindow.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Modal from '#lib/components/ui/Modal.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useSaveCommunityEvent } from '#lib/hooks/useCommunityEvents.svelte.ts';
  import type { Community } from '#lib/services/communities.ts';
  import type { CommunityEvent } from '#lib/services/communityEvents.ts';

  interface CommunityEventFormProps {
    community: Pick<Community, 'community_id' | 'visibility'>;
    /** The event to change. Without it the window makes a new one. */
    event?: CommunityEvent;
    onSaved: (event: CommunityEvent) => void;
    onClose: () => void;
  }
  /** Creates or changes an event for the people that an admin invites. */
  let { community, event, onSaved, onClose }: CommunityEventFormProps = $props();
  const { community_id: communityId, visibility } = $derived(community);
  const save = useSaveCommunityEvent(
    () => communityId,
    () => event?.id,
  );
  let invited = $state<Person[]>(
    untrack(() => event?.invitees ?? []).map((p) => ({ id: p.user_id, username: p.username, avatarUrl: p.avatar_url })),
  );
  let picking = $state(false);
  const ids = $derived(invited.map((person) => person.id));
  const before = $derived(event?.invitees.map((person) => person.user_id) ?? []);
</script>

<EventWindow
  {event}
  changed={ids.length !== before.length || ids.some((id) => !before.includes(id))}
  ok={event ? 'Save changes' : 'Create event'}
  note={invited.length === 0 ? 'Without invited people, only admins see it.' : undefined}
  error={save.isError
    ? errorText(save.error, event ? 'Your changes were not saved. Try again.' : 'The event was not created. Try again.')
    : undefined}
  busy={save.isPending}
  onSubmit={(basics) =>
    save.mutate(
      { ...basics, invited: ids },
      {
        onSuccess: (saved) => {
          onClose();
          onSaved(saved);
        },
      },
    )}
  {onClose}
>
  <div class="event-document">
    <button type="button" class="button" onclick={() => (picking = true)}>
      <Icon name="Users" size={18} />
      {invited.length ? 'Change invited people' : 'Invite people'}
    </button>
    {#if invited.length > 0}
      <span class="truncate">{invited.map((person) => person.username).join(', ')}</span>
    {/if}
  </div>
</EventWindow>
{#if picking}
  <Modal title="Invite people" width={460} onClose={() => (picking = false)}>
    {#snippet footer()}
      <button type="button" class="button is-solid" style:margin-left="auto" onclick={() => (picking = false)}>
        Done
      </button>
    {/snippet}
    <PickPeople
      chosen={invited}
      onChange={(value) => (invited = value)}
      community={{ id: communityId, isPrivate: visibility === 'PRIVATE' }}
    />
  </Modal>
{/if}
