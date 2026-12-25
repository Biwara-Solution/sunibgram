<script lang="ts">
  import { goto } from '$app/navigation';
  import { createForm } from '@tanstack/svelte-form';
  import { createMutation } from '@tanstack/svelte-query';
  import { toast } from 'svelte-sonner';
  import { isCode } from '#lib/platform/api/api.ts';
  import FieldProblem from '#lib/ui/form/FieldProblem.svelte';
  import { problemProps } from '#lib/ui/form/fieldProblem.ts';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { forgotPassword } from './api.ts';
  import { sendVerification } from '#lib/features/auth/send-code/api.ts';
  import AuthPage from '#lib/features/auth/AuthPage.svelte';
  import NewPasswordForm from './NewPasswordForm.svelte';
  import { emailRule } from '#lib/features/auth/fields.ts';
  import { focusWrong, problemOf, textProps } from '#lib/ui/form/form.ts';
  import { codeErrorText } from './newPasswordForm.ts';

  let element = $state<HTMLFormElement>();
  /** The address that has no account, as it was typed. */
  let unknown = $state<string>();

  const send = createMutation(() => ({
    mutationFn: ({ email }: { email: string; typed: string }) => sendVerification(email, 'FORGOT_PASSWORD'),
    onError: (error, { typed }) => {
      if (!isCode(error, 'email_not_found')) return;
      unknown = typed;
      void focusWrong(element);
    },
  }));

  const form = createForm(() => ({
    defaultValues: { email: '' },
    canSubmitWhenInvalid: true,
    onSubmit: ({ value }) => send.mutate({ email: emailRule.parse(value.email), typed: value.email }),
    onSubmitInvalid: () => void focusWrong(element),
  }));
  const sent = form.useSelector((state) => state.submissionAttempts > 0);
  const typed = form.useSelector((state) => state.values.email);
  const email = $derived(send.variables?.email ?? '');
</script>

<svelte:head><title>Reset your password, Sunibgram</title></svelte:head>

<AuthPage
  title={send.isSuccess ? 'Set a new password' : 'Reset your password'}
  text={send.isSuccess ? `We sent a code to ${email}. Look in Junk if it is not there.` : 'We send a code to your BINUS email.'}
>
  {#if send.isSuccess}
    <NewPasswordForm
      {email}
      type="FORGOT_PASSWORD"
      save={({ code, password, again }) => forgotPassword({ email, code, newPassword: password, confirmPassword: again })}
      onSaved={() => {
        toast('Password changed. Log in with the new one.');
        void goto('/login', { replace: true });
      }}
    />
    <p class="auth-more">
      <button type="button" class="link" onclick={() => send.reset()}>Use another email</button>
    </p>
  {:else}
    <form
      bind:this={element}
      method="post"
      class="stack"
      novalidate
      onsubmit={(e) => {
        e.preventDefault();
        void form.handleSubmit();
      }}
    >
      <form.Field name="email" validators={{ onChange: emailRule }}>
        {#snippet children(field)}
          {const wrong = $derived(field.state.value === unknown ? 'No account has this email.' : problemOf(field, sent.current))}
          <label class="field">
            Email
            <input
              type="email"
              autocomplete="username"
              placeholder="you@binus.ac.id"
              {...textProps(field)}
              {...problemProps('email-problem', wrong)}
            />
            <FieldProblem id="email-problem" text={wrong} />
          </label>
        {/snippet}
      </form.Field>
      {#if send.isError && typed.current !== unknown}
        <Problem>
          {codeErrorText(send.error, "Couldn't send the code. Try again.")}
        </Problem>
      {/if}
      <button type="submit" class="button is-solid" {...offWhile(send.isPending)}>Send the code</button>
    </form>
    <p class="auth-more">
      <a href="/login">Back to log in</a>
    </p>
  {/if}
</AuthPage>
