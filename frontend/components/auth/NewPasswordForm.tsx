'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { useMutation } from '@tanstack/react-query';
import { useEffect, useRef } from 'react';
import { FormProvider, useForm } from 'react-hook-form';
import { toast } from 'sonner';
import { z } from 'zod';
import { FieldProblem, problemProps } from '@/components/shared/FieldProblem';
import { ApiError } from '@/lib/api';
import { errorText } from '@/lib/errorText';
import { sendVerification, verifyVerification, type VerificationType } from '@/lib/services/auth';
import { codeRule, NewPasswordFields, NOT_SAME, OLD_CODE, passwordShape, samePasswords } from './fields';
import { offWhile } from '@/lib/offWhile';

const fields = z.object({ code: codeRule, ...passwordShape }).refine(samePasswords, NOT_SAME);

type Values = z.infer<typeof fields>;

/** Why a code or password was refused, in a few words. */
export const codeErrorText = (error: unknown, fallback: string) =>
  error instanceof ApiError && error.status === 429 ? 'Too many tries. Wait 10 minutes.' : errorText(error, fallback);

interface NewPasswordFormProps {
  email: string;
  type: VerificationType;
  save: (values: Values) => Promise<unknown>;
  onSaved: () => void;
}

/** After a code was sent: the code and the new password, saved together. */
export function NewPasswordForm({ email, type, save, onSaved }: NewPasswordFormProps) {
  // The server takes a code once. When only the password itself was not saved, the code still counts.
  const accepted = useRef(false);
  const form = useForm<Values>({
    resolver: zodResolver(fields),
    mode: 'onTouched',
    defaultValues: { code: '', password: '', again: '' },
  });
  const {
    register,
    handleSubmit,
    resetField,
    setError,
    setFocus,
    formState: { errors },
  } = form;

  useEffect(() => setFocus('code'), [setFocus]);

  const resend = useMutation({
    mutationFn: () => sendVerification(email, type),
    onSuccess: () => {
      accepted.current = false;
      change.reset();
      resetField('code');
      setFocus('code');
      toast('Code sent');
    },
  });

  const change = useMutation({
    mutationFn: async (values: Values) => {
      if (!accepted.current) await verifyVerification(email, values.code, type);
      accepted.current = true;
      await save(values);
    },
    onSuccess: onSaved,
    onError: (error) => {
      if (error instanceof ApiError && error.status === 400) {
        accepted.current = false;
        setError('code', { message: OLD_CODE }, { shouldFocus: true });
      }
    },
  });

  const busy = resend.isPending || change.isPending;
  const failed = resend.error ?? (errors.code ? null : change.error);

  return (
    <FormProvider {...form}>
      <form
        method="post"
        className="stack"
        noValidate
        onSubmit={handleSubmit((values) => {
          resend.reset();
          change.mutate(values);
        })}
      >
        {/* Tells a password manager whose password this is. */}
        <input type="text" autoComplete="username" value={email} readOnly hidden />
        <label className="field">
          Code from the email
          <input
            {...register('code')}
            {...problemProps('code-problem', errors.code)}
            inputMode="numeric"
            autoComplete="one-time-code"
            maxLength={6}
            placeholder="6 digits"
          />
          <FieldProblem id="code-problem" text={errors.code?.message} />
        </label>
        <NewPasswordFields label="New password" againLabel="New password again" />
        {failed && (
          <p role="alert" className="error-text">
            {codeErrorText(failed, failed === resend.error ? "Couldn't send the code. Try again." : 'Not saved. Try again.')}
          </p>
        )}
        <div className="form-buttons">
          <button type="submit" className="button is-solid" {...offWhile(busy)}>
            Change password
          </button>
          <button type="button" className="button" {...offWhile(busy)} onClick={() => resend.mutate()}>
            Send a new code
          </button>
        </div>
      </form>
    </FormProvider>
  );
}
