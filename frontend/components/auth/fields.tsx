'use client';

import { useFormContext, useWatch } from 'react-hook-form';
import { z } from 'zod';
import { FieldHint, FieldProblem, hintProps, problemProps } from '@/components/shared/FieldProblem';
import { Check, X } from '@/components/ui/icons';

export const PASSWORD_RULES = 'At least 10 characters, with an uppercase letter, a lowercase letter and a number.';
export const OLD_CODE = 'This code is wrong or older than 10 minutes. Send a new one.';

// Phones like to start an address with a capital.
export const emailRule = z
  .string()
  .trim()
  .toLowerCase()
  .pipe(z.email('Enter your BINUS email.').endsWith('@binus.ac.id', 'Use an email that ends in @binus.ac.id.'));

export const codeRule = z.string().trim().regex(/^\d{6}$/, 'The code has 6 digits.');

export const passwordShape = {
  password: z
    .string()
    .min(10, PASSWORD_RULES)
    .max(72, 'A password can have 72 characters at most.')
    .regex(/[A-Z]/, PASSWORD_RULES)
    .regex(/[a-z]/, PASSWORD_RULES)
    .regex(/\d/, PASSWORD_RULES),
  again: z.string(),
};

export interface PasswordValues {
  password: string;
  again: string;
}

export const samePasswords = (v: PasswordValues) => v.password === v.again;
export const NOT_SAME = { path: ['again'], message: 'The two passwords are not the same.' };

const PARTS: [string, RegExp][] = [
  ['At least 10 characters', /.{10}/],
  ['One uppercase letter', /[A-Z]/],
  ['One lowercase letter', /[a-z]/],
  ['One number', /\d/],
];

/** A new password, twice, inside a FormProvider. The rules tick off while someone types. */
export function NewPasswordFields({ label, againLabel }: { label: string; againLabel: string }) {
  const {
    register,
    control,
    trigger,
    formState: { errors, touchedFields },
  } = useFormContext<PasswordValues>();
  const password = useWatch({ control, name: 'password' });
  const tooLong = (password?.length ?? 0) > 72;

  return (
    <>
      <div className="field">
        <label htmlFor="new-password">{label}</label>
        <input
          id="new-password"
          type="password"
          autoComplete="new-password"
          // Not before someone has typed it again: until then it is unfinished, not wrong.
          {...register('password', { onChange: () => touchedFields.again && void trigger('again') })}
          {...hintProps('password-hint', errors.password)}
        />
        {password && !tooLong ? (
          <ul id="password-hint" className="password-rules">
            {PARTS.map(([text, rule]) => {
              const ok = rule.test(password);
              return (
                <li key={text} className={ok ? 'is-met' : undefined}>
                  {ok ? <Check size={16} /> : <X size={16} />}
                  {ok ? text : `${text}, still missing`}
                </li>
              );
            })}
          </ul>
        ) : (
          <FieldHint id="password-hint" text={PASSWORD_RULES} error={errors.password?.message} />
        )}
      </div>
      <label className="field">
        {againLabel}
        <input
          type="password"
          autoComplete="new-password"
          {...register('again')}
          {...problemProps('again-problem', errors.again)}
        />
        <FieldProblem id="again-problem" text={errors.again?.message} />
      </label>
    </>
  );
}
