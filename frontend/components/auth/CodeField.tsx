import type { ComponentProps } from 'react';
import { FieldProblem, problemProps } from '@/components/shared/FieldProblem';

interface CodeFieldProps extends ComponentProps<'input'> {
  value: string;
  problem?: string;
}

/** Six boxes for a code. It is one real field behind them, so pasting and filling in from the email work. */
export function CodeField({ value, problem, ...input }: CodeFieldProps) {
  return (
    <label className="field">
      6 digit code
      <span className="code-field">
        <input
          {...input}
          {...problemProps('code-problem', problem)}
          inputMode="numeric"
          autoComplete="one-time-code"
          maxLength={6}
        />
        {Array.from({ length: 6 }, (_, i) => (
          <span key={i} aria-hidden="true" className={i === Math.min(value.length, 5) ? 'is-next' : undefined}>
            {value[i]}
          </span>
        ))}
      </span>
      <FieldProblem id="code-problem" text={problem} />
    </label>
  );
}
