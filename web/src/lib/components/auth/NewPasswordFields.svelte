<script lang="ts">
  import type { AnyFieldApi } from '@tanstack/svelte-form';
  import FieldHint from '#lib/components/shared/FieldHint.svelte';
  import FieldProblem from '#lib/components/shared/FieldProblem.svelte';
  import { hintProps, problemProps } from '#lib/components/shared/fieldProblem.ts';
  import Icon from '#lib/components/ui/Icon.svelte';
  import { NOT_SAME, PASSWORD_RULES, passwordShape } from './fields.ts';
  import { problemOf, textProps } from './form.ts';

  const PARTS: [string, RegExp][] = [
    ['At least 10 characters', /.{10}/],
    ['One uppercase letter', /[A-Z]/],
    ['One lowercase letter', /[a-z]/],
    ['One number', /\d/],
  ];

  /** A new password, twice, in a form that has `password` and `again`. The rules tick off while someone types. */
  let {
    form,
    label,
    againLabel,
    sent = false,
  }: {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any -- the type of a form names all its fields
    form: any;
    label: string;
    againLabel: string;
    sent?: boolean;
  } = $props();
</script>

<form.Field name="password" validators={{ onChange: passwordShape.password }}>
  {#snippet children(field: AnyFieldApi)}
    {const password = $derived(field.state.value as string)}
    {const wrong = $derived(problemOf(field, sent))}
    <div class="field">
      <label for="new-password">{label}</label>
      <input
        id="new-password"
        type="password"
        autocomplete="new-password"
        {...textProps(field)}
        {...hintProps('password-hint', wrong)}
      />
      {#if password && password.length <= 72}
        <ul id="password-hint" class="password-rules">
          {#each PARTS as [text, rule] (text)}
            {const ok = $derived(rule.test(password))}
            <li class={ok ? 'is-met' : undefined}>
              <Icon name={ok ? 'Check' : 'X'} size={16} />
              {ok ? text : `${text}, still missing`}
            </li>
          {/each}
        </ul>
      {:else}
        <FieldHint id="password-hint" text={PASSWORD_RULES} error={wrong} />
      {/if}
    </div>
  {/snippet}
</form.Field>
<!-- Not before someone has typed it again: until then it is unfinished, not wrong. -->
<form.Field
  name="again"
  validators={{
    onChangeListenTo: ['password'],
    onChange: ({ value, fieldApi }: { value: string; fieldApi: AnyFieldApi }) =>
      value === fieldApi.form.getFieldValue('password') ? undefined : NOT_SAME.message,
  }}
>
  {#snippet children(field: AnyFieldApi)}
    {const wrong = $derived(problemOf(field, sent))}
    <label class="field">
      {againLabel}
      <input
        type="password"
        autocomplete="new-password"
        {...textProps(field)}
        {...problemProps('again-problem', wrong)}
      />
      <FieldProblem id="again-problem" text={wrong} />
    </label>
  {/snippet}
</form.Field>
