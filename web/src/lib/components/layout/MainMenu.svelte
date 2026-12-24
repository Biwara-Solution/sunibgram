<script lang="ts" module>
  import { goto } from '$app/navigation';
  import LogoutAsk from '#lib/components/settings/LogoutAsk.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Menu from '#lib/components/ui/Menu.svelte';
  import MenuItem from '#lib/components/ui/MenuItem.svelte';
  import { useUpdateUserTheme, useUserSettings } from '#lib/hooks/useUserSettings.svelte.ts';
  import type { UserTheme } from '#lib/services/userSettings.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';

  const THEMES: { value: UserTheme; label: string }[] = [
    { value: 'white', label: 'Light' },
    { value: 'black', label: 'Dark' },
    { value: 'system', label: 'Same as device' },
  ];
</script>

<script lang="ts">
  /** The menu beside the logo. */
  const settings = useUserSettings();
  const theme = $derived(settings.data?.user_theme);
  const updateTheme = useUpdateUserTheme();
  let appearance = $state(false);
  let leaving = $state(false);
</script>

<Menu label={appearance ? 'Appearance' : 'Menu'} align="start" width={240} onClose={() => (appearance = false)}>
  {#snippet trigger(props)}
    <button {...props} class="icon-button" aria-label="Menu" style:color="var(--sec)">
      <Icon name="Menu" size={21} />
    </button>
  {/snippet}
  {#if appearance}
    <button
      type="button"
      role="menuitem"
      class="menu-item"
      style:justify-content="flex-start"
      style:font-weight="600"
      onclick={() => (appearance = false)}
    >
      <Icon name="ArrowLeft" size={20} />Appearance
    </button>
    <hr />
    {#each THEMES as t (t.value)}
      <MenuItem
        keepOpen
        icon={theme === t.value ? 'Check' : undefined}
        checked={theme === t.value}
        onSelect={() => updateTheme.mutate({ user_theme: t.value })}
      >
        {t.label}
      </MenuItem>
    {/each}
  {:else}
    <MenuItem keepOpen icon="ChevronRight" iconSize={18} onSelect={() => (appearance = true)}>Appearance</MenuItem>
    <MenuItem onSelect={() => goto('/settings')}>Settings</MenuItem>
    {#if auth.user?.roleName === 'admin'}
      <MenuItem onSelect={() => goto('/admin')}>Admin</MenuItem>
    {/if}
    <hr />
    <MenuItem onSelect={() => goto('/settings/feedback')}>Send feedback</MenuItem>
    <MenuItem danger onSelect={() => (leaving = true)}>Log out</MenuItem>
  {/if}
</Menu>
{#if leaving}
  <LogoutAsk onClose={() => (leaving = false)} />
{/if}
