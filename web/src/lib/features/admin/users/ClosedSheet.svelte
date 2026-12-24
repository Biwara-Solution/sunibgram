<script lang="ts">
  import { toast } from 'svelte-sonner';
  import Card from '#lib/features/admin/Card.svelte';
  import Sheet from '#lib/features/admin/Sheet.svelte';
  import { exactTime } from '#lib/features/admin/parts.ts';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { useAdminAction } from '#lib/features/admin/useAdmin.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { reopenAccount, type AdminUser } from './api.ts';
  import Person from './Person.svelte';

  let { user, closedAt, onClose }: { user: AdminUser; closedAt: string; onClose: () => void } = $props();
  const open = useAdminAction(
    (_: void, token) => reopenAccount(user.user_id, token),
    { quiet: true },
  );
</script>

<Sheet title="User" text="This account is closed" {onClose}>
  {#snippet footer()}
    {#if open.error}
      <Problem>
        {errorText(open.error, "Couldn't open the account. Try again.")}
      </Problem>
    {/if}
    <button
      type="button"
      class="button"
      {...offWhile(open.isPending)}
      onclick={() =>
        open.mutate(undefined, {
          onSuccess: () => {
            toast('Account is open again');
            onClose();
          },
        })}
    >
      Open account again
    </button>
  {/snippet}
  <Person {user} />
  <Card title="Closed" facts={[['When', exactTime(closedAt)]]}>
    <p class="adm-quote">{user.closed_reason}</p>
  </Card>
</Sheet>
