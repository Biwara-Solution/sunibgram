'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useForm } from 'react-hook-form';
import { toast } from 'sonner';
import { z } from 'zod';
import { FieldProblem, problemProps } from '@/components/shared/FieldProblem';
import { AlertTriangle } from '@/components/ui/icons';
import { ApiError } from '@/lib/api';
import { nextPage } from '@/lib/auth/nextPage';
import { startSession } from '@/lib/auth/session';
import { errorText } from '@/lib/errorText';
import { login } from '@/lib/services/auth';
import { useAuthStore } from '@/stores/authStore';
import { AuthPage } from './AuthPage';
import { emailRule } from './fields';
import { offWhile } from '@/lib/offWhile';

const fields = z.object({ email: emailRule, password: z.string().min(1, 'Enter your password.') });

function problem(error: unknown): string {
  const status = error instanceof ApiError ? error.status : undefined;
  if (status === 401) return 'That email and password do not match. Check both, or reset your password.';
  if (status === 429) return 'Too many tries. Wait 15 minutes.';
  return errorText(error, "Couldn't log in. Try again.");
}

export function Login() {
  const router = useRouter();
  const queryClient = useQueryClient();
  const ended = useAuthStore((s) => s.ended);
  // No default values: what the browser filled in before the page was ready must stay.
  const {
    register,
    handleSubmit,
    formState: { errors },
  } = useForm({ resolver: zodResolver(fields), mode: 'onTouched' });

  const enter = useMutation({
    mutationFn: async (values: z.infer<typeof fields>) => {
      const session = await login(values);
      await startSession(session);
      return session.kept;
    },
    onSuccess: (kept) => {
      if (kept) toast('Welcome back. Your account will not be deleted.');
      queryClient.clear(); // nothing of an earlier person may stay
      router.replace(nextPage(new URLSearchParams(window.location.search).get('next')));
    },
  });

  return (
    <AuthPage title={ended ? 'Please log in again' : 'Log in'} text={ended ? 'You were logged out because your session ended.' : 'Use your BINUS email.'}>
      {enter.isError && (
        <p role="alert" className="auth-alert">
          <AlertTriangle size={20} />
          <span>{problem(enter.error)}</span>
        </p>
      )}
      {/* "post" keeps the password out of the address when the form is sent before the page is ready. */}
      <form method="post" className="stack" noValidate onSubmit={handleSubmit((values) => enter.mutate(values))}>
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
        <label className="field">
          Password
          <input
            type="password"
            autoComplete="current-password"
            {...register('password')}
            {...problemProps('password-problem', errors.password)}
          />
          <FieldProblem id="password-problem" text={errors.password?.message} />
        </label>
        <button type="submit" className="button is-solid" {...offWhile(enter.isPending || enter.isSuccess)}>
          Log in
        </button>
      </form>
      <p className="auth-more">
        <Link href="/forgot-password">Forgot your password?</Link>
      </p>
      <p className="auth-more is-last">
        New here? <Link href="/signup">Create an account</Link>
      </p>
    </AuthPage>
  );
}
