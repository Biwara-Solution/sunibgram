<script lang="ts" module>
  import { page } from '$app/state';
  import { useQueryClient } from '@tanstack/svelte-query';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { useUnreadChats } from '#lib/features/messages/list-chats/useUnreadChats.svelte.ts';
  import { activityFromTop, useNewActivityCount } from '#lib/features/activity/list-activity/useActivity.svelte.ts';
  import { useFeedFromTop } from '#lib/features/home/for-you/useFeedFromTop.svelte.ts';
  import { ACTIVITY, HOME, isCurrent, MESSAGES, type NavItem } from './navItems.ts';

  function useBadge(href: () => string) {
    const activity = useNewActivityCount();
    const chats = useUnreadChats();
    return {
      get current() {
        return href() === ACTIVITY.href ? activity.current : href() === MESSAGES.href ? chats.current : 0;
      },
    };
  }
</script>

<script lang="ts">
  interface NavLinkProps {
    item: NavItem;
    size: number;
    class?: string;
    showLabel?: boolean;
  }
  let { item, size, class: className, showLabel }: NavLinkProps = $props();
  const current = $derived(isCurrent(page.url.pathname, item.href));
  const badge = useBadge(() => item.href);
  const feedFromTop = useFeedFromTop();
  const queryClient = useQueryClient();
</script>

<a
  href={item.href}
  class={className}
  aria-current={current ? 'page' : undefined}
  aria-label={badge.current > 0 ? `${item.label}, ${badge.current} new` : item.label}
  onclick={(e) => {
    if (page.url.pathname !== item.href || (item.href !== HOME.href && item !== ACTIVITY)) return;
    e.preventDefault();
    if (item.href === HOME.href) feedFromTop();
    else activityFromTop(queryClient);
  }}
>
  <Icon name={item.icon} {size} fill={current && item.fills ? 'currentColor' : 'none'} />
  {#if showLabel}
    <span class="side-label truncate">{item.label}</span>
  {/if}
  {#if badge.current > 0}
    <span class="count-badge">{badge.current > 99 ? '99+' : badge.current}</span>
  {/if}
</a>
