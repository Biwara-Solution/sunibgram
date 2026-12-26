<script lang="ts">
  import { createForm } from '@tanstack/svelte-form';
  import { createMutation } from '@tanstack/svelte-query';
  import { onMount, tick, type Snippet } from 'svelte';
  import { toast } from 'svelte-sonner';
  import { isCode } from '#lib/platform/api/api.ts';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { sendVerification, verifyVerification, type VerificationType } from '#lib/features/auth/send-code/api.ts';
  import CodeField from '#lib/features/auth/send-code/CodeField.svelte';
  import NewPasswordField from './NewPasswordField.svelte';
  import { codeRule, OLD_CODE } from '#lib/features/auth/fields.ts';
  import { focusWrong, problemOf, textProps } from '#lib/ui/form/form.ts';
  import { codeErrorText } from './newPasswordForm.ts';

  interface Values {
    code: string;
    password: string;
  }

  interface NewPasswordFormProps {
    email: string;
    type: VerificationType;
    save: (values: Values) => Promise<unknown>;
    onSaved: () => void;
    /** At the start of the last row, before the button. */
    children?: Snippet;
  }
  /** After a code was sent: the code and the new password, saved together. */
  let { email, type, save, onSaved, children: before }: NewPasswordFormProps = $props();

  let element: HTMLFormElement;
  // The server takes a code once. When only the password itself was not saved, the code still counts.
  let accepted = false;
  /** The code that the server refused, as it was typed. */
  let refused = $state<string>();

  const focusCode = () => element.querySelector<HTMLInputElement>('[name="code"]')?.focus();
  onMount(focusCode);

  const again = createMutation(() => ({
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
    defaultValues: { code: '', password: '' },
    canSubmitWhenInvalid: true,
    onSubmit: ({ value }) => {
      again.reset();
      refused = undefined;
      change.mutate(value);
    },
    onSubmitInvalid: () => void focusWrong(element),
  }));
  const sent = form.useSelector((state) => state.submissionAttempts > 0);
  const code = form.useSelector((state) => state.values.code);

  const busy = $derived(again.isPending || change.isPending);
  const failed = $derived(again.error ?? (refused !== undefined && code.current === refused ? null : change.error));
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
      <CodeField
        {...textProps(field)}
        problem={field.state.value === refused ? OLD_CODE : problemOf(field, sent.current)}
      >
        {#snippet resend()}
          <button type="button" class="link" {...offWhile(busy)} onclick={() => again.mutate()}>Send it again</button>
        {/snippet}
      </CodeField>
    {/snippet}
  </form.Field>
  <NewPasswordField {form} label="New password" sent={sent.current} />
  {#if failed}
    <Problem>
      {codeErrorText(failed, failed === again.error ? "Couldn't send the code. Try again." : 'Not saved. Try again.')}
    </Problem>
  {/if}
  <div class="form-buttons">
    {@render before?.()}
    <button type="submit" class="button is-solid" {...offWhile(busy)}>Change password</button>
  </div>
</form>
