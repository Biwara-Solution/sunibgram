'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { useMutation } from '@tanstack/react-query';
import { useRef, useState } from 'react';
import { useForm } from 'react-hook-form';
import { toast } from 'sonner';
import { z } from 'zod';
import { Page } from '@/components/layout/Page';
import { FieldHint, FieldProblem, hintProps, problemProps } from '@/components/shared/FieldProblem';
import { ApiError } from '@/lib/api';
import { errorText } from '@/lib/errorText';
import { changePasswordWithOtp, sendVerification, verifyVerification } from '@/lib/services/auth';
import { useAuthStore } from '@/stores/authStore';

const RULES = 'At least 10 characters, with an uppercase letter, a lowercase letter and a number.';
const OLD_CODE = 'This code is wrong or older than 10 minutes. Send a new one.';

const fields = z
  .object({
    code: z.string().trim().regex(/^\d{6}$/, 'The code has 6 digits.'),
    password: z.string().min(10, RULES).regex(/[A-Z]/, RULES).regex(/[a-z]/, RULES).regex(/\d/, RULES),
    again: z.string(),
  })
  .refine((v) => v.password === v.again, { path: ['again'], message: 'The two passwords are not the same.' });

type Values = z.infer<typeof fields>;

export default function PasswordPage() {
  const token = useAuthStore((s) => s.token);
  const email = useAuthStore((s) => s.user?.email);
  // The server takes a code once. When only the password itself was not saved, the code still counts.
  const accepted = useRef(false);
  const [hasCode, setHasCode] = useState(false);
  const {
    register,
    handleSubmit,
    reset,
    resetField,
    setError,
    setFocus,
    formState: { errors },
  } = useForm<Values>({
    resolver: zodResolver(fields),
    mode: 'onTouched',
    defaultValues: { code: '', password: '', again: '' },
  });

  const send = useMutation({
    mutationFn: () => sendVerification(email!, 'CHANGE_PASSWORD'),
    onSuccess: () => {
      accepted.current = false;
      setHasCode(true);
      resetField('code');
      toast('Code sent');
      setTimeout(() => setFocus('code'));
    },
  });

  const save = useMutation({
    mutationFn: async ({ code, password, again }: Values) => {
      if (!accepted.current) await verifyVerification(email!, code, 'CHANGE_PASSWORD');
      accepted.current = true;
      await changePasswordWithOtp({ newPassword: password, confirmPassword: again }, token!);
    },
    onSuccess: () => {
      toast('Password changed');
      accepted.current = false;
      reset();
      setHasCode(false);
    },
    onError: (error) => {
      if (error instanceof ApiError && error.status === 400) {
        accepted.current = false;
        setError('code', { message: OLD_CODE }, { shouldFocus: true });
      }
    },
  });

  const failed = (send.isError && send.error) || (save.isError && !errors.code && save.error);

  return (
    <Page title="Password" back="/settings">
      <form className="edit-profile" noValidate onSubmit={handleSubmit((values) => save.mutate(values))}>
        <p style={{ color: 'var(--sec)' }}>
          We send a code to your BINUS email. You need it to set a new password. Your other devices are logged out.
        </p>
        {hasCode && (
          <>
            {/* Tells a password manager whose password this is. */}
            <input type="text" autoComplete="username" value={email ?? ''} readOnly hidden />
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
            <label className="field">
              New password
              <input
                type="password"
                autoComplete="new-password"
                {...register('password')}
                {...hintProps('password-hint', errors.password)}
              />
              <FieldHint id="password-hint" text={RULES} error={errors.password?.message} />
            </label>
            <label className="field">
              New password again
              <input
                type="password"
                autoComplete="new-password"
                {...register('again')}
                {...problemProps('again-problem', errors.again)}
              />
              <FieldProblem id="again-problem" text={errors.again?.message} />
            </label>
          </>
        )}
        {failed && (
          <p role="alert" className="error-text">
            {failed instanceof ApiError && failed.status === 429
              ? 'Too many tries. Wait 10 minutes.'
              : errorText(failed, failed === send.error ? "Couldn't send the code. Try again." : 'Not saved. Try again.')}
          </p>
        )}
        <div className="form-buttons">
          {hasCode && (
            <button type="submit" className="button is-solid" disabled={save.isPending || send.isPending}>
              Change password
            </button>
          )}
          <button
            type="button"
            className={hasCode ? 'button' : 'button is-solid'}
            disabled={!email || send.isPending || save.isPending}
            onClick={() => send.mutate()}
          >
            {hasCode ? 'Send a new code' : 'Send the code'}
          </button>
        </div>
      </form>
    </Page>
  );
}
