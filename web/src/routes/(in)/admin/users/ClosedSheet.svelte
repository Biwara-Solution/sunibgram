<script lang="ts">
  import { toast } from 'svelte-sonner';
  import Card from '#lib/components/admin/Card.svelte';
  import Sheet from '#lib/components/admin/Sheet.svelte';
  import { exactTime } from '#lib/components/admin/parts.ts';
  import Problem from '#lib/components/ui/Problem.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useAdminAction } from '#lib/hooks/useAdmin.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import { reopenAccount, type AdminUser } from '#lib/services/admin.ts';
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
