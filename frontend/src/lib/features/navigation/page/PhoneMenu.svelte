<script lang="ts">
  import { MediaQuery } from 'svelte/reactivity';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import FacultyTag from '#lib/features/people/faculty/FacultyTag.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import Switch from '#lib/ui/form/Switch.svelte';
  import { useMyProfile } from '#lib/features/people/my-profile/useMyProfile.svelte.ts';
  import { useUpdateUserTheme, useUserSettings } from '#lib/features/people/settings/useUserSettings.svelte.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import { COMMUNITIES, EVENTS, LIKED, SAVED, type NavItem } from '#lib/features/navigation/navItems.ts';

  /** What does not fit in the bottom bar. */
  let drawer = $state<HTMLDialogElement>();
  const myProfileResult = useMyProfile();
  const { data: me } = $derived(myProfileResult);
  const settings = useUserSettings();
  const theme = $derived(settings.data?.user_theme);
  const deviceIsDark = new MediaQuery('(prefers-color-scheme: dark)');
  const updateTheme = useUpdateUserTheme();
  const close = () => drawer?.close();
  const links = $derived<NavItem[]>([
    COMMUNITIES,
    EVENTS,
    SAVED,
    LIKED,
    { href: '/settings', label: 'Settings', icon: 'Settings' },
    ...(auth.user?.roleName === 'admin' ? [{ href: '/admin', label: 'Admin', icon: 'Shield' } as const] : []),
  ]);
</script>

<button type="button" class="icon-button" aria-label="Open menu" onclick={() => drawer?.showModal()}>
  <Icon name="Menu" size={22} />
</button>
<dialog
  bind:this={drawer}
  aria-label="Menu"
  class="drawer"
  onclick={(e) => {
    if (e.target === e.currentTarget) close();
  }}
>
  <div class="drawer-body">
    <div style:display="flex" style:align-items="center" style:gap="12px" style:padding="6px 10px 18px">
      <Avatar username={me?.username ?? ''} avatarUrl={me?.avatar} size={46} />
      <div style:flex="1" style:min-width="0">
        <div
          style:display="flex"
          style:align-items="center"
          style:gap="7px"
          style:font-size="16px"
          style:font-weight="600"
        >
          <span class="truncate">{me?.username}</span>
          <FacultyTag name={me?.faculty?.faculty_name} />
        </div>
        <a href="/profile" onclick={close} class="link" style:color="var(--link)" style:font-size="14px">
          See your profile
        </a>
      </div>
      <button type="button" class="icon-button" aria-label="Close menu" onclick={close}>
        <Icon name="X" size={22} />
      </button>
    </div>
    <nav aria-label="More">
      {#each links as { href, label, icon } (href)}
        <a {href} onclick={close} class="drawer-item">
          <Icon name={icon} size={23} />
          {label}
        </a>
      {/each}
    </nav>
    <div class="drawer-theme">
      <span>
        <span style:display="block" style:font-weight="500">Dark theme</span>
        <span style:display="block" style:color="var(--ter)" style:font-size="13.5px" style:line-height="19px">
          {theme === 'system' ? 'Follows your device until you change it' : 'You chose this yourself'}
        </span>
      </span>
      <Switch
        label="Dark theme"
        checked={theme === 'black' || (theme === 'system' && deviceIsDark.current)}
        onChange={(dark) => updateTheme.mutate({ user_theme: dark ? 'black' : 'white' })}
      />
    </div>
    <!-- The message of the hook lies behind this drawer. -->
    {#if updateTheme.isError}
      <Problem style="margin: 0 10px">Couldn't save the theme. Try again.</Problem>
    {/if}
  </div>
</dialog>
