<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements';
  import FieldProblem from '#lib/components/shared/FieldProblem.svelte';
  import { problemProps } from '#lib/components/shared/fieldProblem.ts';

  interface CodeFieldProps extends HTMLInputAttributes {
    value: string;
    problem?: string;
  }
  /** Six boxes for a code. It is one real field behind them, so pasting and filling in from the email work. */
  let { value, problem, ...input }: CodeFieldProps = $props();
</script>

<label class="field">
  6 digit code
  <span class="code-field">
    <input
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
  </span>
  <FieldProblem id="code-problem" text={problem} />
</label>
