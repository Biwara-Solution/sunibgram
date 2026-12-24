<script lang="ts" module>
  import { toast } from 'svelte-sonner';
  import Ask from '#lib/components/ui/Ask.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useBan } from '#lib/hooks/useCommunityMutations.svelte.ts';

  const MAX_REASON = 200;
</script>

<script lang="ts">
  interface AskBanProps {
    communityId: number;
    userId: number;
    username: string;
    onClose: () => void;
  }
  let { communityId, userId, username, onClose }: AskBanProps = $props();
  let reason = $state('');
  const ban = useBan(() => communityId);
</script>

<Ask
  danger
  title={`Ban ${username}?`}
  text="They are removed and cannot come back until an admin lifts the ban."
  ok="Ban"
  busy={ban.isPending}
  error={ban.isError ? errorText(ban.error, "Couldn't ban them. Try again.") : undefined}
  onOk={() =>
    ban.mutate(
      { userId, reason: reason.trim() },
      {
        onSuccess: () => {
          onClose();
          toast(`${username} banned`);
        },
      },
    )}
  {onClose}
>
  <label class="field">
    Reason, for other admins<input
      value={reason}
      maxlength={MAX_REASON}
      placeholder="Optional"
      autocomplete="off"
      oninput={(e) => (reason = e.currentTarget.value)}
    />
  </label>
</Ask>
