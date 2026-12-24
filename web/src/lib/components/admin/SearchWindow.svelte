<script lang="ts" module>
  import { goto } from '$app/navigation';
  import DialogShell from '#lib/components/ui/DialogShell.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import type { IconName } from '#lib/components/ui/icons.ts';

  const PLACES: { href: string; label: string; icon: IconName }[] = [
    { href: '/admin/users', label: 'Users', icon: 'User' },
    { href: '/admin/reports', label: 'Reports', icon: 'Flag' },
    { href: '/admin/events', label: 'Events', icon: 'CalendarDays' },
    { href: '/admin/feedback', label: 'Feedback', icon: 'MessageSquare' },
  ];
</script>

<script lang="ts">
  /** Ctrl K. Without words it goes to a list, with words it searches in one. */
  let { onClose }: { onClose: () => void } = $props();
  let text = $state('');
  const words = $derived(text.trim());
  const to = (href: string) => (words ? `${href}?q=${encodeURIComponent(words)}` : href);
</script>

<DialogShell label="Search" class="dialog adm-find" width={576} {onClose}>
  <form
    role="search"
    onsubmit={(e) => {
      e.preventDefault();
      if (!words) return;
      void goto(to(PLACES[0].href));
      onClose();
    }}
  >
    <Icon name="Search" size={17} />
    <input
      data-autofocus
      value={text}
      maxlength={100}
      autocomplete="off"
      autocapitalize="none"
      enterkeyhint="search"
      aria-label="Search users, reports, events"
      placeholder="Search users, reports, events"
      oninput={(e) => (text = e.currentTarget.value)}
    />
    <button type="button" class="button is-plain" onclick={onClose}>Close</button>
  </form>
  <h2>{words ? 'Search in' : 'Go to'}</h2>
  <ul>
    {#each PLACES as { href, label, icon } (href)}
      <li>
        <a href={to(href)} class="adm-link" onclick={onClose}>
          <Icon name={icon} size={17} />
          <span class="truncate">{words ? `${label}: ${words}` : label}</span>
        </a>
      </li>
    {/each}
  </ul>
</DialogShell>
