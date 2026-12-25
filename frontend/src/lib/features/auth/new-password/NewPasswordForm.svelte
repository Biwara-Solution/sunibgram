<script lang="ts">
  import { createForm } from '@tanstack/svelte-form';
  import { createMutation } from '@tanstack/svelte-query';
  import { onMount, tick } from 'svelte';
  import { toast } from 'svelte-sonner';
  import { isCode } from '#lib/platform/api/api.ts';
  import FieldProblem from '#lib/ui/form/FieldProblem.svelte';
  import { problemProps } from '#lib/ui/form/fieldProblem.ts';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { sendVerification, verifyVerification, type VerificationType } from '#lib/features/auth/send-code/api.ts';
  import NewPasswordFields from './NewPasswordFields.svelte';
  import { codeRule, OLD_CODE, type PasswordValues } from '#lib/features/auth/fields.ts';
  import { focusWrong, problemOf, textProps } from '#lib/ui/form/form.ts';
  import { codeErrorText } from './newPasswordForm.ts';

  type Values = PasswordValues & { code: string };

  interface NewPasswordFormProps {
    email: string;
    type: VerificationType;
    save: (values: Values) => Promise<unknown>;
    onSaved: () => void;
  }
  /** After a code was sent: the code and the new password, saved together. */
  let { email, type, save, onSaved }: NewPasswordFormProps = $props();

  let element: HTMLFormElement;
  // The server takes a code once. When only the password itself was not saved, the code still counts.
  let accepted = false;
  /** The code that the server refused, as it was typed. */
  let refused = $state<string>();

  const focusCode = () => element.querySelector<HTMLInputElement>('[name="code"]')?.focus();
  onMount(focusCode);

  const resend = createMutation(() => ({
    mutationFn: () => sendVerification(email, type),
    onSuccess: () => {
      accepted = false;
      refused = undefined;
      change.reset();
      form.resetField('code');
      focusCode();
      toast('Code sent');
    },
  }));

  const change = createMutation(() => ({
    mutationFn: async (values: Values) => {
      const code = codeRule.parse(values.code);
      if (!accepted) await verifyVerification(email, code, type);
      accepted = true;
      await save({ ...values, code });
    },
    onSuccess: () => onSaved(),
    onError: (error, values) => {
      if (!['wrong_code', 'code_expired', 'code_not_verified'].some((code) => isCode(error, code))) return;
      accepted = false;
      refused = values.code;
      void tick().then(focusCode);
    },
  }));

  const form = createForm(() => ({
    defaultValues: { code: '', password: '', again: '' },
    canSubmitWhenInvalid: true,
    onSubmit: ({ value }) => {
      resend.reset();
      refused = undefined;
      change.mutate(value);
    },
    onSubmitInvalid: () => void focusWrong(element),
  }));
  const sent = form.useSelector((state) => state.submissionAttempts > 0);
  const code = form.useSelector((state) => state.values.code);

  const busy = $derived(resend.isPending || change.isPending);
  const failed = $derived(resend.error ?? (refused !== undefined && code.current === refused ? null : change.error));
</script>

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
  <!-- Tells a password manager whose password this is. -->
  <input type="text" autocomplete="username" value={email} readonly hidden />
  <form.Field name="code" validators={{ onChange: codeRule }}>
    {#snippet children(field)}
      {const wrong = $derived(field.state.value === refused ? OLD_CODE : problemOf(field, sent.current))}
      <label class="field">
        Code from the email
        <input
          {...textProps(field)}
          {...problemProps('code-problem', wrong)}
          inputmode="numeric"
          autocomplete="one-time-code"
          maxlength={6}
          placeholder="6 digits"
        />
        <FieldProblem id="code-problem" text={wrong} />
      </label>
    {/snippet}
  </form.Field>
  <NewPasswordFields {form} label="New password" againLabel="New password again" sent={sent.current} />
  {#if failed}
    <Problem>
      {codeErrorText(failed, failed === resend.error ? "Couldn't send the code. Try again." : 'Not saved. Try again.')}
    </Problem>
  {/if}
  <div class="form-buttons">
    <button type="submit" class="button is-solid" {...offWhile(busy)}>Change password</button>
    <button type="button" class="button" {...offWhile(busy)} onclick={() => resend.mutate()}>Send a new code</button>
  </div>
</form>
