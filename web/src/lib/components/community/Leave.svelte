<script lang="ts">
  import { goto } from '$app/navigation';
  import { isCode } from '#lib/api.ts';
  import Ask from '#lib/components/ui/Ask.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useLeaveCommunity } from '#lib/hooks/useCommunityMutations.svelte.ts';
  import type { Community } from '#lib/services/communities.ts';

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
