<script lang="ts" module>
  import { toast } from 'svelte-sonner';
  import FieldProblem from '#lib/components/shared/FieldProblem.svelte';
  import { problemProps } from '#lib/components/shared/fieldProblem.ts';
  import Ask from '#lib/components/ui/Ask.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useAdminAction } from '#lib/hooks/useAdmin.svelte.ts';
  import { closeAccount, type AdminUser } from '#lib/services/admin.ts';

  const REASON_MAX = 500;
</script>

<script lang="ts">
  let { user, onDone, onClose }: { user: AdminUser; onDone: () => void; onClose: () => void } = $props();
  let reason = $state('');
  let problem = $state<string>();
  const close = useAdminAction(
    (_: void, token) => closeAccount(user.user_id, reason.trim(), token),
    { quiet: true },
  );
</script>

<Ask
  title={`Close the account of ${user.username}?`}
  text="They are logged out, cannot log in, and nobody sees their profile or posts. You can open it again."
  ok={close.isPending ? 'Closing' : 'Close account'}
  danger
  busy={close.isPending}
  error={close.error ? errorText(close.error, "Couldn't close the account. Try again.") : undefined}
  onOk={() => {
    if (!reason.trim()) problem = 'Write a reason first.';
    else
      close.mutate(undefined, {
        onSuccess: () => {
          toast('Account closed');
          onDone();
        },
      });
  }}
  {onClose}
>
  <label class="field">
    Reason, they get it by email<textarea
      value={reason}
      rows={3}
      maxlength={REASON_MAX}
      oninput={(e) => {
        reason = e.currentTarget.value;
        problem = undefined;
      }}
      {...problemProps('reason-problem', problem)}></textarea>
    <FieldProblem id="reason-problem" text={problem} />
  </label>
</Ask>
