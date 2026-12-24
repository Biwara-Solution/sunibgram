<script lang="ts">
  import { goto } from '$app/navigation';
  import { toast } from 'svelte-sonner';
  import AskBan from '#lib/features/communities/ban/AskBan.svelte';
  import PersonRow from '#lib/features/people/PersonRow.svelte';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useChangeMember } from './useChangeMember.svelte.ts';
  import type { CommunityPerson } from '#lib/features/communities/community.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';

  interface MemberProps {
    person: CommunityPerson;
    communityId: number;
    communityName: string;
  }
  let { person, communityId, communityName }: MemberProps = $props();
  const { user_id: userId, username, role, can_manage } = $derived(person);
  const isMe = $derived(auth.user?.id === userId);
  const change = useChangeMember(() => communityId);
  let asking = $state<'promote' | 'demote' | 'remove' | 'ban'>();
  const isAdmin = $derived(role === 'ADMIN');
  const canStepDown = $derived(isMe && isAdmin);
  const questions = $derived({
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
  } as const);
  // An admin cannot be banned, so that question comes first.
  const questionBeforeBan = $derived({
    ...questions.demote,
    title: 'Take the admin role first',
    text: `${username} is an admin. You can ban them after that.`,
  });
  const question = $derived(asking === 'ban' ? isAdmin && questionBeforeBan : asking && questions[asking]);
  const ask = (what: typeof asking) => {
    change.reset();
    asking = what;
  };
</script>

{#snippet menu()}
    <Menu label={username} style="flex: none">
      {#snippet trigger(props)}
        <button {...props} class="icon-button" aria-label={`Options for ${username}`}>
          <Icon name="MoreHorizontal" size={20} />
        </button>
      {/snippet}
      {#if can_manage && !isAdmin}
        <MenuItem icon="ShieldCheck" onSelect={() => ask('promote')}>Make admin</MenuItem>
      {/if}
      {#if isAdmin}
        <MenuItem icon="ShieldCheck" onSelect={() => ask('demote')}>
          {isMe ? 'Stop being an admin' : 'Take the admin role'}
        </MenuItem>
      {/if}
      <MenuItem icon="User" onSelect={() => goto(`/profile/${userId}`)}>View profile</MenuItem>
      {#if can_manage}
        <hr />
        <MenuItem danger icon="UserX" onSelect={() => ask('remove')}>Remove</MenuItem>
        <MenuItem danger icon="Ban" onSelect={() => ask('ban')}>Ban</MenuItem>
      {/if}
    </Menu>
{/snippet}

<PersonRow
  {userId}
  {username}
  avatarUrl={person.avatar_url}
  faculty={person.faculty}
  isFollowing={person.is_following}
  text={`${isAdmin ? 'Admin' : 'Member'}${isMe ? ', you' : ''}`}
  action={can_manage || canStepDown ? menu : undefined}
/>
{#if asking === 'ban' && !isAdmin}
  <AskBan {communityId} {userId} {username} onClose={() => (asking = undefined)} />
{/if}
{#if question}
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
            asking = undefined;
            toast(question.done);
          },
        },
      )}
    onClose={() => (asking = undefined)}
  />
{/if}
