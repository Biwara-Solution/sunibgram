<script lang="ts">
  import Page from '#lib/features/navigation/page/Page.svelte';
  import ReportWindow from '#lib/features/reports/send-report/ReportWindow.svelte';
  import FollowButton from '#lib/features/people/follow/FollowButton.svelte';
  import MessageButton from '#lib/features/messages/open-chat/MessageButton.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Menu from '#lib/ui/menu/Menu.svelte';
  import MenuItem from '#lib/ui/menu/MenuItem.svelte';
  import { useAccountAction } from '#lib/features/people/block-and-mute/useAccountAction.svelte.ts';
  import { useIsRequested } from '#lib/features/people/follow/useFollowRequests.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import type { UserProfile } from '#lib/features/people/profile.ts';
  import Head from './Head.svelte';
  import Posts from './Posts.svelte';
  import { shareProfile } from './profileView.ts';

  let { user }: { user: UserProfile } = $props();
  const accountActionResult = useAccountAction(
    () => user.id,
    () => user.username,
  );
  const { act, isPending } = $derived(accountActionResult);
  const requested = useIsRequested(() => user.id);
  let reporting = $state(false);
  const name = $derived(user.username);
  const locked = $derived(!!user.is_private && !user.is_following);
</script>

{#snippet menu()}<Menu label={name}>
    {#snippet trigger(props)}
      <button {...props} class="icon-button" aria-label={`More options for ${name}`}>
        <Icon name="MoreHorizontal" size={22} />
      </button>
    {/snippet}
    <MenuItem icon="Link2" onSelect={() => void shareProfile(user.id)}>Copy link to profile</MenuItem>
    <hr />
    {#if !user.is_blocked}
      <MenuItem icon="VolumeX" onSelect={() => act({ kind: 'mute', on: !user.is_muted })}>
        {user.is_muted ? 'Unmute' : 'Mute'}
        {name}
      </MenuItem>
    {/if}
    <MenuItem danger icon="Ban" onSelect={() => act({ kind: 'block', on: !user.is_blocked })}>
      {user.is_blocked ? 'Unblock' : 'Block'}
      {name}
    </MenuItem>
    <MenuItem danger icon="Flag" onSelect={() => (reporting = true)}>Report</MenuItem>
  </Menu>{/snippet}

<Page title={name} back="/" extra={menu} phoneExtra={menu}>
  <Head {user} canOpenPeople={!locked && !user.is_blocked}>
    {#if user.is_blocked}
      <button type="button" class="button" {...offWhile(isPending)} onclick={() => act({ kind: 'block', on: false })}>
        Unblock
      </button>
    {:else}
      {#key user.id}
        <FollowButton
          userId={user.id}
          username={name}
          initialFollowing={!!user.is_following}
          isPrivate={user.is_private}
          class="button is-solid"
        />
      {/key}
      <MessageButton userId={user.id} class="button" />
    {/if}
  </Head>
  {#if user.is_blocked}
    <Empty title="You blocked this account" text="You do not see each other's posts or messages." />
  {:else if locked}
    <Empty
      icon="Lock"
      title="This account is private"
      text={requested.current ? `You see their posts when ${name} says yes.` : `Follow ${name} to see their posts.`}
    />
  {:else}
    <Posts {user} />
  {/if}
  {#if reporting}
    <ReportWindow target={{ user: user.id }} onClose={() => (reporting = false)} />
  {/if}
</Page>
