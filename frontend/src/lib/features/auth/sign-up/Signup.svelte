<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { createForm } from '@tanstack/svelte-form';
  import { createMutation, useQueryClient } from '@tanstack/svelte-query';
  import { tick } from 'svelte';
  import { toast } from 'svelte-sonner';
  import { isCode } from '#lib/platform/api/api.ts';
  import { useUsernameFree } from '#lib/features/people/edit-profile/nameFields.svelte.ts';
  import type { PickedPhoto } from '#lib/features/people/edit-profile/photoField.ts';
  import { nameRule, usernameRule } from '#lib/features/people/edit-profile/rules.ts';
  import FieldHint from '#lib/ui/form/FieldHint.svelte';
  import FieldProblem from '#lib/ui/form/FieldProblem.svelte';
  import { hintProps, problemProps } from '#lib/ui/form/fieldProblem.ts';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import AboutYou from './AboutYou.svelte';
  import { register as createAccount } from './api.ts';
  import { emailProblem, fields, FIRST, forgetDraft, keepDraft, NOTHING, readDraft, rules, SECOND, STEPS, type Name } from './signUp.ts';
  import { sendVerification, verifyVerification } from '#lib/features/auth/send-code/api.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import AuthPage from '#lib/features/auth/AuthPage.svelte';
  import CodeField from '#lib/features/auth/send-code/CodeField.svelte';
  import NewPasswordField from '#lib/features/auth/new-password/NewPasswordField.svelte';
  import { codeRule, OLD_CODE } from '#lib/features/auth/fields.ts';
  import { UNIVERSITIES, universityOf } from '#lib/features/auth/universities.ts';
  import { leave, problemOf, textProps } from '#lib/ui/form/form.ts';
  import { codeErrorText } from '#lib/features/auth/new-password/newPasswordForm.ts';

  const EMAIL_TAKEN = 'This email already has an account.';
  const NAME_TAKEN = 'Someone already has this username.';

  const queryClient = useQueryClient();
  const asked = $derived(Number(page.url.searchParams.get('step')) || 1);
  // A reload loses the password, so it starts at the first step again.
  let reached = $state(1);
  const step = $derived(Math.min(Math.max(Math.trunc(asked), 1), reached));
  let photo = $state<PickedPhoto>();
  /** The server takes a code once, so remember for which email it was sent and accepted. */
  let code = $state<{ email: string; accepted: boolean }>();
  /** What the server refused, shown at its field until the field changes. */
  let refusal = $state<{ name: 'email' | 'username' | 'code'; message: string; value: string }>();

  let element: HTMLFormElement;
  let wanted: Name | undefined;
  const focus = (name: Name) => element.querySelector<HTMLElement>(`[name="${name}"]`)?.focus();

  const draft = { ...NOTHING, ...readDraft() };
  const form = createForm(() => ({ defaultValues: draft }));
  const values = form.useSelector((state) => state.values);
  const email = $derived(values.current.email.trim().toLowerCase());
  const university = $derived(universityOf(values.current.university));
  const username = useUsernameFree(
    () => values.current.username,
    () => '',
  );
  const isFree = $derived(usernameRule.safeParse(values.current.username).success ? username.data : undefined);

  $effect(() => keepDraft(values.current));
  $effect(() => {
    if (photo) {
      const { url } = photo;
      return () => URL.revokeObjectURL(url);
    }
  });
  // The cursor waits for the step that has its field.
  $effect(() => {
    const field = step === 3 ? 'code' : wanted;
    wanted = undefined;
    if (field) focus(field);
  });

  const goTo = (next: number) => {
    reached = Math.max(reached, next);
    void goto(next === 1 ? '/signup' : `/signup?step=${next}`, { reset: false });
  };

  /** Shows the problem at the field that has it. */
  const refuse = (name: 'email' | 'username' | 'code', message: string) => {
    refusal = { name, message, value: form.state.values[name] };
    const there = name === 'code' ? 3 : 1;
    if (step === there) void tick().then(() => focus(name));
    else {
      wanted = name;
      goTo(there);
    }
  };

  const refusedAt = (name: string, value: unknown) =>
    refusal?.name === name && refusal.value === value ? refusal.message : undefined;

  const send = createMutation(() => ({
    mutationFn: (to: string) => sendVerification(to, 'REGISTER'),
    onSuccess: (_answer, to) => {
      code = { email: to, accepted: false };
      form.resetField('code');
      if (step === 3) {
        focus('code');
        toast('Code sent');
      } else goTo(3);
    },
    onError: (error) => {
      if (isCode(error, 'email_taken')) refuse('email', EMAIL_TAKEN);
    },
  }));

  const create = createMutation(() => ({
    mutationFn: async () => {
      const all = fields.parse(form.state.values);
      if (!code?.accepted) await verifyVerification(all.email, all.code, 'REGISTER');
      code = { email: all.email, accepted: true };
      return createAccount({
        ...all,
        agreeToTerms: all.terms,
        avatar: photo?.file,
      });
    },
    onSuccess: ({ access_token }) => {
      // The account exists now. Without a session they log in by hand.
      if (access_token) auth.signIn(access_token);
      forgetDraft();
      queryClient.clear(); // nothing of an earlier person may stay
      void goto(access_token ? '/' : '/login', { replace: true });
    },
    onError: (error) => {
      if (isCode(error, 'username_taken')) refuse('username', NAME_TAKEN);
      else if (isCode(error, 'email_taken')) refuse('email', EMAIL_TAKEN);
      else if (['wrong_code', 'code_expired', 'code_not_verified'].some((c) => isCode(error, c))) {
        code = { email, accepted: false };
        refuse('code', OLD_CODE);
      }
    },
  }));

  /** Counts as touched, so a problem goes away while someone fixes it. */
  const isOk = async (names: Name[]) => {
    for (const name of names) {
      form.setFieldMeta(name, (meta) => ({ ...meta, isTouched: true, isBlurred: true }));
      await form.validateField(name, 'change');
    }
    const wrong = names.find((name) => form.getFieldMeta(name)?.errors.length);
    if (wrong) focus(wrong);
    return !wrong;
  };

  const isSent = $derived(code?.email === email);
  const busy = $derived(send.isPending || create.isPending || create.isSuccess);

  const next = async () => {
    send.reset();
    create.reset();
    refusal = undefined;
    if (step === 1) {
      if (!(await isOk(FIRST))) return;
      const free = username.data ?? (await username.refetch()).data;
      if (free === false) refuse('username', NAME_TAKEN);
      else goTo(2);
    } else if (step === 2) {
      if (!(await isOk(SECOND))) return;
      if (isSent && code?.accepted) create.mutate();
      else if (isSent) goTo(3);
      else send.mutate(email);
    } else if (await isOk(['code'])) {
      create.mutate();
    }
  };

  const failed = $derived(send.error ?? create.error);
  const isAtField = $derived(!!refusal && refusedAt(refusal.name, values.current[refusal.name]) !== undefined);
  const heading = $derived(
    [
      { title: 'Create your account', text: `Join with your ${university.short} email.` },
      { title: 'About you', text: 'Faculty and campus shape your feed. The rest is optional.' },
      { title: `Check your ${university.short} email`, text: `We sent a code to ${email}. Look in Junk if it is not there.` },
    ][step - 1],
  );
</script>

<svelte:head><title>Create your account, Sunibgram</title></svelte:head>

<AuthPage withPicture {...heading} steps={STEPS} {step}>
  <form
    bind:this={element}
    method="post"
    class="stack"
    novalidate
    onsubmit={(e) => {
      e.preventDefault();
      void next();
    }}
  >
    {#if step === 1}
      <form.Field name="university">
        {#snippet children(field)}
          <div class="field" role="radiogroup" aria-labelledby="university-label" aria-describedby="university-hint">
            <span id="university-label">University</span>
            <small id="university-hint">Only {UNIVERSITIES.map((one) => one.short).join(' and ')} for now</small>
            {#each UNIVERSITIES as one (one.id)}
              <label class="university">
                <img {...one.logo} alt="" />
                <span>
                  <b>{one.name}</b>
                  {one.ending}
                </span>
                <input
                  type="radio"
                  name="university"
                  checked={one.id === university.id}
                  onchange={() => field.handleChange(one.id)}
                />
              </label>
            {/each}
          </div>
        {/snippet}
      </form.Field>
      <div class="field-pair">
        <form.Field name="name" validators={{ onChange: nameRule }}>
          {#snippet children(field)}
            {const wrong = $derived(problemOf(field))}
            <label class="field">
              Full name
              <input
                autocomplete="name"
                placeholder="Your full name"
                {...textProps(field)}
                {...problemProps('name-problem', wrong)}
              />
              <FieldProblem id="name-problem" text={wrong} />
            </label>
          {/snippet}
        </form.Field>
        <form.Field name="username" validators={{ onChange: usernameRule }}>
          {#snippet children(field)}
            {const wrong = $derived(refusedAt('username', field.state.value) ??
              problemOf(field) ??
              (isFree === false ? NAME_TAKEN : undefined))}
            <label class="field">
              Username
              <input
                autocomplete="off"
                autocapitalize="none"
                spellcheck={false}
                placeholder="username"
                {...textProps(field)}
                {...hintProps('username-hint', wrong)}
              />
              <FieldHint
                id="username-hint"
                text={isFree
                  ? 'Free to use'
                  : username.isFetching
                    ? 'Checking'
                    : 'Letters, numbers, _'}
                error={wrong}
              />
            </label>
          {/snippet}
        </form.Field>
      </div>
      <form.Field
        name="email"
        validators={{
          onChangeListenTo: ['university'],
          onChange: ({ value, fieldApi }) => emailProblem(value, fieldApi.form.getFieldValue('university')),
        }}
      >
        {#snippet children(field)}
          {const wrong = $derived(refusedAt('email', field.state.value) ?? problemOf(field))}
          <label class="field">
            {university.short} email
            <input
              type="email"
              autocomplete="username"
              placeholder="you{university.ending}"
              {...textProps(field)}
              {...problemProps('email-problem', wrong)}
            />
            <FieldProblem id="email-problem" text={wrong} />
          </label>
        {/snippet}
      </form.Field>
      {#if refusedAt('email', values.current.email) === EMAIL_TAKEN}
        <a href="/login" class="button">Log in instead</a>
      {/if}
      <NewPasswordField {form} label="Password" />
      <form.Field name="terms" validators={{ onChange: rules.terms }}>
        {#snippet children(field)}
          {const wrong = $derived(problemOf(field))}
          <div class="field">
            <label class="choice">
              <input
                type="checkbox"
                name="terms"
                checked={field.state.value}
                onchange={(e) => field.handleChange(e.currentTarget.checked)}
                onblur={() => leave(field)}
                {...problemProps('terms-problem', wrong)}
              />
              <span>
                I accept the
                <a href="/about/terms" target="_blank" rel="noopener">Terms</a>
                and the
                <a href="/about/privacy" target="_blank" rel="noopener">Privacy page</a>
              </span>
            </label>
            <FieldProblem id="terms-problem" text={wrong} />
          </div>
        {/snippet}
      </form.Field>
    {/if}
    {#if step === 2}
      <AboutYou {form} username={values.current.username} bind:photo />
    {/if}
    {#if step === 3}
      <form.Field name="code" validators={{ onChange: codeRule }}>
        {#snippet children(field)}
          <CodeField {...textProps(field)} problem={refusedAt('code', field.state.value) ?? problemOf(field)}>
            {#snippet resend()}
              <button type="button" class="link" {...offWhile(busy)} onclick={() => send.mutate(email)}>
                Send it again
              </button>
            {/snippet}
          </CodeField>
        {/snippet}
      </form.Field>
    {/if}
    {#if failed && !isAtField}
      <Problem>
        {codeErrorText(
          failed,
          failed === send.error ? "Couldn't send the code. Try again." : "Couldn't create the account. Try again.",
        )}
      </Problem>
    {/if}
    <button type="submit" class="button is-solid" {...offWhile(busy)}>
      {create.isPending || create.isSuccess
        ? 'Creating account'
        : step === 3 || (step === 2 && isSent && code?.accepted)
          ? 'Create account'
          : step === 2 && !isSent
            ? 'Send the code'
            : 'Continue'}
    </button>
  </form>

  {#if step === 1}
    <p class="auth-more is-last">
      Already have an account? <a href="/login">Log in</a>
    </p>
  {/if}
  {#if step === 2}
    <p class="auth-more">
      <a href="/signup">Back</a>
    </p>
  {/if}
  {#if step === 3}
    <p class="auth-more">
      <a href="/signup">Use another email</a>
    </p>
  {/if}
</AuthPage>
