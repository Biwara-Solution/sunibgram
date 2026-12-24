<script lang="ts">
  import { goto } from '$app/navigation';
  import { page } from '$app/state';
  import { createForm } from '@tanstack/svelte-form';
  import { createMutation, useQueryClient } from '@tanstack/svelte-query';
  import { tick } from 'svelte';
  import { z } from 'zod';
  import { isCode } from '#lib/api.ts';
  import PhotoField from '#lib/components/profile/PhotoField.svelte';
  import { useUsernameFree } from '#lib/components/profile/nameFields.svelte.ts';
  import type { PickedPhoto } from '#lib/components/profile/photoField.ts';
  import { bioRule, birthdayRule, nameRule, usernameRule } from '#lib/components/profile/rules.ts';
  import FieldHint from '#lib/components/shared/FieldHint.svelte';
  import FieldProblem from '#lib/components/shared/FieldProblem.svelte';
  import { hintProps, problemProps } from '#lib/components/shared/fieldProblem.ts';
  import { useFacultyLocations } from '#lib/hooks/useFacultyLocations.svelte.ts';
  import { useFaculties } from '#lib/hooks/useSearch.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import { register as createAccount, sendVerification, verifyVerification } from '#lib/services/auth.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';
  import AuthPage from './AuthPage.svelte';
  import CodeField from './CodeField.svelte';
  import NewPasswordFields from './NewPasswordFields.svelte';
  import { codeRule, emailRule, NOT_SAME, OLD_CODE, passwordShape, samePasswords } from './fields.ts';
  import { leave, problemOf, textProps } from './form.ts';
  import { codeErrorText } from './newPasswordForm.ts';

  const EMAIL_TAKEN = 'This email already has an account.';
  const NAME_TAKEN = 'Someone already has this username.';

  const rules = {
    terms: z.boolean().refine((ok) => ok, 'Accept the terms to create an account.'),
    facultyId: z.string().min(1, 'Choose your faculty.'),
    facultyLocationId: z.string().min(1, 'Choose your campus.'),
  };

  const fields = z
    .object({
      name: nameRule,
      username: usernameRule,
      email: emailRule,
      ...passwordShape,
      ...rules,
      gender: z.string(),
      birthdayDate: birthdayRule,
      bio: bioRule,
      code: codeRule,
    })
    .refine(samePasswords, NOT_SAME);

  type Values = z.infer<typeof fields>;
  type Name = keyof Values;

  const NOTHING: Values = {
    name: '',
    username: '',
    email: '',
    password: '',
    again: '',
    terms: false,
    facultyId: '',
    facultyLocationId: '',
    gender: 'prefer_not_to_say',
    birthdayDate: '',
    bio: '',
    code: '',
  };

  const FIRST: Name[] = ['name', 'username', 'email', 'password', 'again', 'terms'];
  const SECOND: Name[] = ['facultyId', 'facultyLocationId', 'gender', 'birthdayDate', 'bio'];

  // What was typed survives a reload of this tab. Never the password.
  const DRAFT = 'signup-draft';

  function readDraft(): Partial<Values> {
    try {
      return JSON.parse(sessionStorage.getItem(DRAFT) ?? '{}') as Partial<Values>;
    } catch {
      return {};
    }
  }

  function keepDraft(values: Values) {
    try {
      sessionStorage.setItem(
        DRAFT,
        JSON.stringify({ ...values, password: undefined, again: undefined, code: undefined }),
      );
    } catch {
      // Storage is full or turned off. The form works without it.
    }
  }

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
  const username = useUsernameFree(
    () => values.current.username,
    () => '',
  );
  const isFree = $derived(usernameRule.safeParse(values.current.username).success ? username.data : undefined);
  const faculties = useFaculties();
  const campuses = useFacultyLocations();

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
      goTo(3);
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
        confirmPassword: all.again,
        agreeToTerms: all.terms,
        avatar: photo?.file,
      });
    },
    onSuccess: ({ access_token }) => {
      // The account exists now. Without a session they log in by hand.
      if (access_token) auth.signIn(access_token);
      sessionStorage.removeItem(DRAFT);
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
      { title: 'Create your account', text: 'You need an email that ends in @binus.ac.id.' },
      { title: 'About you', text: 'Faculty and campus shape your feed. The rest is optional.' },
      { title: 'Check your BINUS email', text: `We sent a code to ${email}. Look in Junk if it is not there.` },
    ][step - 1],
  );
</script>

<svelte:head><title>Create your account, Sunibgram</title></svelte:head>

<AuthPage {...heading} step={`Step ${step} of 3`}>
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
                ? 'Free to use.'
                : username.isFetching
                  ? 'Checking if it is free.'
                  : '3 to 30 letters, numbers or underscores.'}
              error={wrong}
            />
          </label>
        {/snippet}
      </form.Field>
      <form.Field name="email" validators={{ onChange: emailRule }}>
        {#snippet children(field)}
          {const wrong = $derived(refusedAt('email', field.state.value) ?? problemOf(field))}
          <label class="field">
            BINUS email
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
      {#if refusedAt('email', values.current.email) === EMAIL_TAKEN}
        <a href="/login" class="button">Log in instead</a>
      {/if}
      <NewPasswordFields {form} label="Password" againLabel="Password again" />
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
      <PhotoField
        username={values.current.username || 'u'}
        url={photo?.url}
        onPick={(value) => (photo = value)}
        onRemove={() => (photo = undefined)}
      />
      {#if faculties.isError || campuses.isError}
        <p role="alert" class="error-text">
          Couldn't load the faculties and campuses.
          <button
            type="button"
            onclick={() => {
              void faculties.refetch();
              void campuses.refetch();
            }}
          >
            Try again
          </button>
        </p>
      {/if}
      <form.Field name="facultyId" validators={{ onChange: rules.facultyId }}>
        {#snippet children(field)}
          {const wrong = $derived(problemOf(field))}
          <label class="field">
            Faculty
            <select {...textProps(field)} {...hintProps('faculty-hint', wrong)}>
              <option value="">Choose your faculty</option>
              {#each faculties.data ?? [] as f (f.faculty_id)}
                <option value={String(f.faculty_id)}>{f.faculty_name}</option>
              {/each}
            </select>
            <FieldHint id="faculty-hint" text="Cannot be changed later." error={wrong} />
          </label>
        {/snippet}
      </form.Field>
      <form.Field name="facultyLocationId" validators={{ onChange: rules.facultyLocationId }}>
        {#snippet children(field)}
          {const wrong = $derived(problemOf(field))}
          <label class="field">
            Campus
            <select {...textProps(field)} {...hintProps('campus-hint', wrong)}>
              <option value="">Choose your campus</option>
              {#each campuses.data ?? [] as campus (campus.id)}
                <option value={String(campus.id)}>{campus.name}</option>
              {/each}
            </select>
            <FieldHint id="campus-hint" text="Can be changed once every 6 months." error={wrong} />
          </label>
        {/snippet}
      </form.Field>
      <form.Field name="gender">
        {#snippet children(field)}
          <label class="field">
            Gender
            <select {...textProps(field)}>
              <option value="prefer_not_to_say">Prefer not to say</option>
              <option value="female">Female</option>
              <option value="male">Male</option>
              <option value="other">Other</option>
            </select>
          </label>
        {/snippet}
      </form.Field>
      <form.Field name="birthdayDate" validators={{ onChange: birthdayRule }}>
        {#snippet children(field)}
          {const wrong = $derived(problemOf(field))}
          <label class="field">
            Birthday (optional)
            <input type="date" autocomplete="bday" {...textProps(field)} {...hintProps('birthday-hint', wrong)} />
            <FieldHint id="birthday-hint" text="Only you can see this." error={wrong} />
          </label>
        {/snippet}
      </form.Field>
      <form.Field name="bio" validators={{ onChange: bioRule }}>
        {#snippet children(field)}
          {const wrong = $derived(problemOf(field))}
          <label class="field">
            Bio (optional)
            <textarea
              rows={3}
              placeholder="What should classmates know?"
              {...textProps(field)}
              {...problemProps('bio-problem', wrong)}></textarea>
            <FieldProblem id="bio-problem" text={wrong} />
          </label>
        {/snippet}
      </form.Field>
    {/if}
    {#if step === 3}
      <form.Field name="code" validators={{ onChange: codeRule }}>
        {#snippet children(field)}
          <CodeField {...textProps(field)} problem={refusedAt('code', field.state.value) ?? problemOf(field)} />
        {/snippet}
      </form.Field>
    {/if}
    {#if failed && !isAtField}
      <p role="alert" class="error-text">
        {codeErrorText(
          failed,
          failed === send.error ? "Couldn't send the code. Try again." : "Couldn't create the account. Try again.",
        )}
      </p>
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
      Nothing arrived?
      <button type="button" class="link" {...offWhile(busy)} onclick={() => send.mutate(email)}>Send it again</button>
    </p>
    <p class="auth-more">
      <a href="/signup">Use another email</a>
    </p>
  {/if}
</AuthPage>
