<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLInputAttributes } from 'svelte/elements';
  import FieldProblem from '#lib/ui/form/FieldProblem.svelte';
  import { problemProps } from '#lib/ui/form/fieldProblem.ts';

  interface CodeFieldProps extends HTMLInputAttributes {
    value: string;
    problem?: string;
    /** At the end of the label: how to get another code. */
    resend: Snippet;
  }
  /** Six boxes for a code. It is one real field behind them, so pasting and filling in from the email work. */
  let { value, problem, resend, ...input }: CodeFieldProps = $props();
</script>

<div class="field">
  <div class="field-top">
    <label for="code">Code from the email</label>
    {@render resend()}
  </div>
  <div class="code-field">
    <input
      id="code"
      {...input}
      {value}
      {...problemProps('code-problem', problem)}
      inputmode="numeric"
      autocomplete="one-time-code"
      maxlength={6}
    />
    {#each [0, 1, 2, 3, 4, 5] as i (i)}
      <span aria-hidden="true" class={i === Math.min(value.length, 5) ? 'is-next' : undefined}>{value[i]}</span>
    {/each}
  </div>
  <FieldProblem id="code-problem" text={problem} />
</div>
