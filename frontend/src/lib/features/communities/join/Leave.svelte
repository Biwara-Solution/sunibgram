<script lang="ts">
  import { goto } from '$app/navigation';
  import { isCode } from '#lib/platform/api/api.ts';
  import Ask from '#lib/ui/dialog/Ask.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useLeaveCommunity } from './useJoin.svelte.ts';
  import type { Community } from '#lib/features/communities/community.ts';

  let { community, onClose }: { community: Community; onClose: () => void } = $props();
  const { community_id: id, name, visibility } = $derived(community);
  const leave = useLeaveCommunity(() => community);
</script>

{#if isCode(leave.error, 'only_community_admin')}
  <Ask
    title="Choose a new admin first"
    text="You are the only admin. Pick someone, then you can leave."
    ok="Choose an admin"
    onOk={() => goto(`/communities/${id}/members`)}
    {onClose}
  />
{:else}
  <Ask
    danger
    title={`Leave ${name}?`}
    text={visibility === 'PRIVATE' ? 'To come back you have to ask an admin again.' : 'You can join again any time.'}
    ok="Leave"
    busy={leave.isPending}
    error={leave.isError ? errorText(leave.error, "Couldn't leave. Try again.") : undefined}
    onOk={() => leave.mutate(undefined, { onSuccess: onClose })}
    {onClose}
  />
{/if}
