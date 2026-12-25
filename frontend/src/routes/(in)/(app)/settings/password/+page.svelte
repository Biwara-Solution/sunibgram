<script lang="ts">
  import { createMutation } from '@tanstack/svelte-query';
  import { toast } from 'svelte-sonner';
  import NewPasswordForm from '#lib/features/auth/new-password/NewPasswordForm.svelte';
  import { codeErrorText } from '#lib/features/auth/new-password/newPasswordForm.ts';
  import Page from '#lib/features/navigation/page/Page.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { changePasswordWithOtp } from '#lib/features/auth/new-password/api.ts';
  import { sendVerification } from '#lib/features/auth/send-code/api.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';

  const send = createMutation(() => ({
    mutationFn: () => sendVerification(auth.user!.email!, 'CHANGE_PASSWORD'),
    onSuccess: () => toast('Code sent'),
  }));
</script>

<Page title="Password" back="/settings">
  <div class="edit-profile">
    <p style:color="var(--sec)">
      We send a code to your BINUS email. You need it to set a new password. Your other devices are logged out.
    </p>
    {#if send.isSuccess && auth.user?.email}
      <NewPasswordForm
        email={auth.user?.email}
        type="CHANGE_PASSWORD"
        save={({ password, again }) =>
          changePasswordWithOtp({ newPassword: password, confirmPassword: again }, auth.token!)}
        onSaved={() => {
          toast('Password changed');
          send.reset();
        }}
      />
    {:else}
      {#if send.isError}
        <Problem>
          {codeErrorText(send.error, "Couldn't send the code. Try again.")}
        </Problem>
      {/if}
      <button
        type="button"
        class="button is-solid"
        {...offWhile(!auth.user?.email || send.isPending)}
        onclick={() => send.mutate()}
      >
        Send the code
      </button>
    {/if}
  </div>
</Page>
