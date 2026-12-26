<script lang="ts">
  import { goto } from '$app/navigation';
  import { createForm } from '@tanstack/svelte-form';
  import { createMutation, useQueryClient } from '@tanstack/svelte-query';
  import { onMount } from 'svelte';
  import { toast } from 'svelte-sonner';
  import { z } from 'zod';
  import { isCode } from '#lib/platform/api/api.ts';
  import { nextPage } from './nextPage.ts';
  import { refreshOnce } from '#lib/platform/session/refreshClient.ts';
  import FieldProblem from '#lib/ui/form/FieldProblem.svelte';
  import { problemProps } from '#lib/ui/form/fieldProblem.ts';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { login } from './api.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import AuthPage from '#lib/features/auth/AuthPage.svelte';
  import { emailRule } from '#lib/features/auth/fields.ts';
  import { focusWrong, problemOf, textProps } from '#lib/ui/form/form.ts';

  function problem(error: unknown): string {
    if (isCode(error, 'wrong_login')) return 'That email and password do not match. Check both, or reset your password.';
    if (isCode(error, 'too_many')) return 'Too many tries. Wait 15 minutes.';
    return errorText(error, "Couldn't log in. Try again.");
  }

  const next = () => void goto(nextPage(new URLSearchParams(window.location.search).get('next')), { replace: true });
  // Someone who is signed in already goes on to the app.
  onMount(async () => {
    const session = await refreshOnce();
    if (session.status !== 'ok' || enter.isPending || enter.isSuccess) return;
    auth.signIn(session.accessToken);
    next();
  });
  const queryClient = useQueryClient();
  const enter = createMutation(() => ({
    mutationFn: login,
    onSuccess: ({ access_token, kept }) => {
      auth.signIn(access_token!);
      if (kept) toast('Welcome back. Your account will not be deleted.');
      queryClient.clear(); // nothing of an earlier person may stay
      next();
    },
  }));

  let element = $state<HTMLFormElement>();
  const form = createForm(() => ({
    defaultValues: { email: '', password: '' },
    canSubmitWhenInvalid: true,
    onSubmit: ({ value }) => enter.mutate({ email: emailRule.parse(value.email), password: value.password }),
    onSubmitInvalid: () => void focusWrong(element),
  }));
  const sent = form.useSelector((state) => state.submissionAttempts > 0);
</script>

<svelte:head><title>Log in, Sunibgram</title></svelte:head>

<AuthPage
  withPicture
  title={auth.ended ? 'Please log in again' : 'Log in'}
  text={auth.ended ? 'You were logged out because your session ended.' : 'Use your university email.'}
>
  {#if enter.isError}
    <Problem>{problem(enter.error)}</Problem>
  {/if}
  <!-- "post" keeps the password out of the address if the browser ever sends the form itself. -->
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
        {const wrong = $derived(problemOf(field, sent.current))}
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
    <form.Field name="password" validators={{ onChange: z.string().min(1, 'Enter your password.') }}>
      {#snippet children(field)}
        {const wrong = $derived(problemOf(field, sent.current))}
        <label class="field">
          Password
          <input
            type="password"
            autocomplete="current-password"
            {...textProps(field)}
            {...problemProps('password-problem', wrong)}
          />
          <FieldProblem id="password-problem" text={wrong} />
        </label>
      {/snippet}
    </form.Field>
    <button type="submit" class="button is-solid" {...offWhile(enter.isPending || enter.isSuccess)}>Log in</button>
  </form>
  <p class="auth-more">
    <a href="/forgot-password">Forgot your password?</a>
  </p>
  <p class="auth-more is-last">
    New here? <a href="/signup">Create an account</a>
  </p>
</AuthPage>
