<script lang="ts">
  import type { AnyFieldApi } from '@tanstack/svelte-form';
  import FieldHint from '#lib/ui/form/FieldHint.svelte';
  import { hintProps } from '#lib/ui/form/fieldProblem.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { passwordRule } from '#lib/features/auth/fields.ts';
  import { problemOf, textProps } from '#lib/ui/form/form.ts';

  const PARTS: [string, RegExp][] = [
    ['At least 10 characters', /.{10}/],
    ['One uppercase letter', /[A-Z]/],
    ['One lowercase letter', /[a-z]/],
    ['One number', /\d/],
  ];

  /** A new password, in a form that has `password`. The rules tick off while someone types. */
  let {
    form,
    label,
    sent = false,
  }: {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any -- the type of a form names all its fields
    form: any;
    label: string;
    sent?: boolean;
  } = $props();
  let isShown = $state(false);
</script>

<form.Field name="password" validators={{ onChange: passwordRule }}>
  {#snippet children(field: AnyFieldApi)}
    {const password = $derived(field.state.value as string)}
    {const wrong = $derived(problemOf(field, sent))}
    <div class="field">
      <label for="new-password">{label}</label>
      <div class="password-input">
        <input
          id="new-password"
          type={isShown ? 'text' : 'password'}
          autocomplete="new-password"
          autocapitalize="none"
          spellcheck={false}
          {...textProps(field)}
          {...hintProps('password-hint', wrong)}
        />
        <!-- The cursor stays in the field when the button is pressed with a mouse or a finger. -->
        <button
          type="button"
          aria-label={isShown ? 'Hide password' : 'Show password'}
          onmousedown={(e) => e.preventDefault()}
          onclick={() => (isShown = !isShown)}
        >
          {isShown ? 'Hide' : 'Show'}
        </button>
      </div>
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
        <FieldHint id="password-hint" text="10 or more, with A-Z, a-z, 0-9" error={wrong} />
      {/if}
    </div>
  {/snippet}
</form.Field>
