<script lang="ts" module>
  import type { Snippet } from 'svelte';
  import Avatar from '#lib/ui/avatar/Avatar.svelte';
  import DialogShell from '#lib/ui/dialog/DialogShell.svelte';
  import Empty from '#lib/ui/state/Empty.svelte';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Logo from '#lib/ui/icon/Logo.svelte';
  import { useMyProfile } from '#lib/features/people/my-profile/useMyProfile.svelte.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import Links from './Links.svelte';
  import SearchWindow from './SearchWindow.svelte';
  import ThemeButton from './ThemeButton.svelte';

  const COLLAPSED_KEY = 'sunibgram-admin-menu';

  function wasCollapsed() {
    try {
      return localStorage.getItem(COLLAPSED_KEY) === 'collapsed';
    } catch {
      return false;
    }
  }
</script>

<script lang="ts">
  /** The admin has its own bar, menu and colours. Students never load it. */
  let { children }: { children: Snippet } = $props();
  const profile = useMyProfile();
  const me = $derived(profile.data);
  const isAdmin = $derived(auth.user?.roleName === 'admin');
  let collapsed = $state(wasCollapsed());
  let open = $state<'menu' | 'search'>();
  const close = () => (open = undefined);
  // The pages set their own titles, so this one is only for a reader who may not see them.
  $effect(() => {
    if (!isAdmin) document.title = 'Admins only, Sunibgram';
  });
  const onKey = (e: KeyboardEvent) => {
    if (!isAdmin || e.key.toLowerCase() !== 'k' || !(e.ctrlKey || e.metaKey) || document.querySelector('dialog[open]'))
      return;
    e.preventDefault();
    open = 'search';
  };
  const collapse = () => {
    collapsed = !collapsed;
    try {
      localStorage.setItem(COLLAPSED_KEY, collapsed ? 'collapsed' : 'open');
    } catch {
      // Private windows can refuse storage. The menu still works for this visit.
    }
  };
</script>

<svelte:window onkeydown={onKey} />

{#snippet name()}
  <span class="adm-name">Sunibgram<span>Admin</span></span>
{/snippet}

{#snippet backLink(title?: string)}
  <a href="/" class="adm-link" {title}>
    <Icon name="ArrowLeft" size={17} />
    <span>Back to Sunibgram</span>
  </a>
{/snippet}

{#snippet account()}<a href="/profile" class="icon-button" aria-label={`Your account${me ? `, ${me.username}` : ''}`}>
    <Avatar username={me?.username ?? ''} avatarUrl={me?.avatar} size={32} />
  </a>{/snippet}

{#if !isAdmin}
  <main id="main" style:padding-top="18vh">
    <Empty title="Admins only" text="Your account cannot open this page.">
      <a href="/" class="button">Back to Sunibgram</a>
    </Empty>
  </main>
{:else}
  <div class="adm" data-collapsed={collapsed || undefined}>
    <a href="#main" class="skip-link">Skip to content</a>
    <div class="adm-top">
      <header class="adm-bar">
        <a href="/admin" class="adm-home">
          <Logo size={24} />
          {@render name()}
        </a>
        <button type="button" class="adm-search" aria-keyshortcuts="Control+K" onclick={() => (open = 'search')}>
          <Icon name="Search" size={16} />
          <span>Search users, reports, events</span>
          <kbd>Ctrl K</kbd>
        </button>
        <div class="adm-bar-end">
          <ThemeButton />
          {@render account()}
        </div>
      </header>
    </div>
    <header class="adm-phone-bar">
      <button type="button" class="icon-button" aria-label="Open the menu" onclick={() => (open = 'menu')}>
        <Icon name="Menu" size={20} />
      </button>
      <Logo size={22} />
      {@render name()}
      <button type="button" class="icon-button" aria-label="Search" onclick={() => (open = 'search')}>
        <Icon name="Search" size={20} />
      </button>
      {@render account()}
    </header>
    <div class="adm-body">
      <aside class="adm-side">
        <Links titles={collapsed} />
        <div class="adm-side-foot">
          {@render backLink(collapsed ? 'Back to Sunibgram' : undefined)}
          <button
            type="button"
            class="icon-button"
            aria-label={collapsed ? 'Expand the menu' : 'Collapse the menu'}
            aria-expanded={!collapsed}
            onclick={collapse}
          >
            {#if collapsed}
              <Icon name="PanelOpen" size={17} />
            {:else}
              <Icon name="PanelClose" size={17} />
            {/if}
          </button>
        </div>
      </aside>
      <main id="main" class="adm-main">
        {@render children()}
      </main>
    </div>
    {#if open === 'menu'}
      <DialogShell label="Menu" class="adm-drawer" onClose={close}>
        <header>
          <h2>Menu</h2>
          <button type="button" class="icon-button" aria-label="Close the menu" onclick={close}>
            <Icon name="X" size={20} />
          </button>
        </header>
        <Links onOpen={close} />
        <footer>
          {@render backLink()}
          <ThemeButton />
        </footer>
      </DialogShell>
    {/if}
    {#if open === 'search'}
      <SearchWindow onClose={close} />
    {/if}
  </div>
{/if}
