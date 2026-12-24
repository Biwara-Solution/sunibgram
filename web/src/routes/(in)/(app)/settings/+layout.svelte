<script lang="ts" module>
  import { page } from '$app/state';
  import type { Snippet } from 'svelte';
  import TwoPane from '#lib/components/layout/TwoPane.svelte';
  import LogoutAsk from '#lib/components/settings/LogoutAsk.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import type { IconName } from '#lib/components/ui/icons.ts';

  const GROUPS: { title: string; links: { href: string; label: string; icon: IconName }[] }[] = [
    {
      title: 'Your account',
      links: [
        { href: '/settings/account', label: 'Account', icon: 'User' },
        { href: '/settings/password', label: 'Password', icon: 'Lock' },
        { href: '/settings/archive', label: 'Archive', icon: 'Archive' },
      ],
    },
    {
      title: 'Who can see and reach you',
      links: [
        { href: '/settings/privacy', label: 'Privacy', icon: 'Shield' },
        { href: '/settings/blocked', label: 'Blocked and muted', icon: 'Ban' },
      ],
    },
    {
      title: 'The app',
      links: [
        { href: '/settings/theme', label: 'Theme', icon: 'Moon' },
        { href: '/about/algorithm', label: 'How the feed works', icon: 'Eye' },
        { href: '/settings/feedback', label: 'Send feedback', icon: 'SquarePen' },
      ],
    },
  ];
</script>

<script lang="ts">
  let { children }: { children: Snippet } = $props();
  let leaving = $state(false);
  const open = $derived(page.url.pathname === '/settings' ? '/settings/account' : page.url.pathname);
</script>

<TwoPane show={page.url.pathname === '/settings' ? 'list' : 'page'} title="Settings">
  {#snippet list()}
    <nav aria-label="Settings" class="settings-list">
      {#each GROUPS as { title, links } (title)}
        <section>
          <h3>{title}</h3>
          {#each links as { href, label, icon } (href)}
            <a {href} aria-current={open === href ? 'page' : undefined}>
              <Icon name={icon} size={20} />
              <span>{label}</span>
              <Icon name="ChevronRight" size={16} />
            </a>
          {/each}
        </section>
      {/each}
      <button type="button" class="button" onclick={() => (leaving = true)}>Log out</button>
      {#if leaving}
        <LogoutAsk onClose={() => (leaving = false)} />
      {/if}
    </nav>
  {/snippet}
  {@render children()}
</TwoPane>
