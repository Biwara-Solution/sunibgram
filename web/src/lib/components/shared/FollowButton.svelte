<script lang="ts">
  import Ask from '#lib/components/ui/Ask.svelte';
  import { useIsRequested } from '#lib/hooks/useFollowRequests.svelte.ts';
  import { useFollowUser } from '#lib/hooks/useFollowUser.svelte.ts';

  interface FollowButtonProps {
    userId: number;
    username: string;
    initialFollowing: boolean;
    /** Following it is a request, and leaving it means asking again. */
    isPrivate?: boolean;
    followsYou?: boolean;
    class?: string;
  }
  let {
    userId,
    username,
    initialFollowing,
    isPrivate,
    followsYou,
    class: className = 'button is-small',
  }: FollowButtonProps = $props();
  // Follows the page, and a tap changes it at once.
  let following = $derived(initialFollowing);
  let asking = $state(false);
  const requested = useIsRequested(() => userId);
  const { follow, unfollow } = useFollowUser(() => userId);
  const start = () => {
    following = !isPrivate;
    follow.mutate(undefined, {
      onSuccess: (answer) => (following = !answer.requested),
      onError: () => (following = false),
    });
  };
  const stop = () => {
    asking = false;
    following = false;
    unfollow.mutate(undefined, { onError: () => (following = !requested.current) });
  };
  const [label, action] = $derived<[string, () => void]>(
    requested.current
      ? [isPrivate ? 'Requested. Cancel?' : 'Requested', stop]
      : following
        ? ['Following', isPrivate ? () => (asking = true) : stop]
        : [isPrivate ? 'Ask to follow' : followsYou ? 'Follow back' : 'Follow', start],
  );
</script>

<button
  type="button"
  aria-label={`${label} ${username}`}
  class={following || requested.current ? className.replace(' is-solid', '') : className}
  onclick={(e) => {
    e.stopPropagation();
    action();
  }}
>
  {label}
</button>
{#if asking}
  <Ask
    danger
    title={`Unfollow ${username}?`}
    text="Their account is private. You will have to ask to follow them again."
    ok="Unfollow"
    onOk={stop}
    onClose={() => (asking = false)}
  />
{/if}
