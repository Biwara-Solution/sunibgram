'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { useMutation } from '@tanstack/react-query';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useForm } from 'react-hook-form';
import { toast } from 'sonner';
import { z } from 'zod';
import { FieldProblem, problemProps } from '@/components/shared/FieldProblem';
import { ApiError } from '@/lib/api';
import { forgotPassword, sendVerification } from '@/lib/services/auth';
import { AuthPage } from './AuthPage';
import { emailRule } from './fields';
import { codeErrorText, NewPasswordForm } from './NewPasswordForm';
import { offWhile } from '@/lib/offWhile';

const fields = z.object({ email: emailRule });

export function ForgotPassword() {
  const router = useRouter();
  const {
    register,
    handleSubmit,
    setError,
    formState: { errors },
  } = useForm({ resolver: zodResolver(fields), mode: 'onTouched' });

  const send = useMutation({
    mutationFn: ({ email }: z.infer<typeof fields>) => sendVerification(email, 'FORGOT_PASSWORD'),
    onError: (error) => {
      if (error instanceof ApiError && error.message === 'email not found') {
        setError('email', { message: 'No account has this email.' }, { shouldFocus: true });
      }
    },
  });

  if (send.isSuccess) {
    const { email } = send.variables;
    return (
      <AuthPage title="Set a new password" text={`We sent a code to ${email}. Look in Junk if it is not there.`}>
        <NewPasswordForm
          email={email}
          type="FORGOT_PASSWORD"
          save={({ code, password, again }) => forgotPassword({ email, code, newPassword: password, confirmPassword: again })}
          onSaved={() => {
            toast('Password changed. Log in with the new one.');
            router.replace('/login');
          }}
        />
        <p className="auth-more">
          <button type="button" className="link" onClick={() => send.reset()}>
            Use another email
          </button>
        </p>
      </AuthPage>
    );
  }

  return (
    <AuthPage title="Reset your password" text="We send a code to your BINUS email.">
      <form method="post" className="stack" noValidate onSubmit={handleSubmit((values) => send.mutate(values))}>
        <label className="field">
          Email
          <input
            type="email"
            autoComplete="username"
            placeholder="you@binus.ac.id"
            {...register('email')}
            {...problemProps('email-problem', errors.email)}
          />
          <FieldProblem id="email-problem" text={errors.email?.message} />
        </label>
        {send.isError && !errors.email && (
          <p role="alert" className="error-text">
            {codeErrorText(send.error, "Couldn't send the code. Try again.")}
          </p>
        )}
        <button type="submit" className="button is-solid" {...offWhile(send.isPending)}>
          Send the code
        </button>
      </form>
      <p className="auth-more">
        <Link href="/login">Back to log in</Link>
      </p>
    </AuthPage>
  );
}
