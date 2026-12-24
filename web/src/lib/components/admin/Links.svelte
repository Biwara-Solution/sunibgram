<script lang="ts" module>
  import { page } from '$app/state';
  import Icon from '#lib/components/ui/Icon.svelte';
  import type { IconName } from '#lib/components/ui/icons.ts';

  const GROUPS: { href: string; label: string; icon: IconName }[][] = [
    [{ href: '/admin', label: 'Overview', icon: 'LayoutDashboard' }],
    [
      { href: '/admin/users', label: 'Users', icon: 'User' },
      { href: '/admin/roles', label: 'Roles', icon: 'Shield' },
      { href: '/admin/feedback', label: 'Feedback', icon: 'MessageSquare' },
    ],
    [
      { href: '/admin/reports', label: 'Reports', icon: 'Flag' },
      { href: '/admin/report-types', label: 'Report types', icon: 'AlertTriangle' },
    ],
    [
      { href: '/admin/events', label: 'Events', icon: 'CalendarDays' },
      { href: '/admin/faculties', label: 'Faculties', icon: 'GraduationCap' },
      { href: '/admin/categories', label: 'Categories', icon: 'Tags' },
    ],
    [{ href: '/admin/database', label: 'Database', icon: 'Database' }],
  ];
</script>

<script lang="ts">
  let { onOpen, titles }: { onOpen?: () => void; titles?: boolean } = $props();
</script>

<nav aria-label="Admin">
  {#each GROUPS as links (links[0].href)}
    <ul>
      {#each links as { href, label, icon } (href)}
        <li>
          <a
            {href}
            class="adm-link"
            title={titles ? label : undefined}
            aria-current={page.url.pathname === href || (href !== '/admin' && page.url.pathname.startsWith(`${href}/`))
              ? 'page'
              : undefined}
            onclick={onOpen}
          >
            <Icon name={icon} size={17} />
            <span>{label}</span>
          </a>
        </li>
      {/each}
    </ul>
  {/each}
</nav>
