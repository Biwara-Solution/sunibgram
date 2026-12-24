'use client';

import { useMutation } from '@tanstack/react-query';
import { useRef, useState } from 'react';
import { toast } from 'sonner';
import { FieldProblem, problemProps } from '@/components/shared/FieldProblem';
import { Ask } from '@/components/ui/Modal';
import { useLogout } from '@/hooks/useLogout';
import { ApiError } from '@/lib/api';
import { errorText } from '@/lib/errorText';
import { deleteAccount } from '@/lib/services/auth';
import { useAuthStore } from '@/stores/authStore';

/** The end of the Account page. */
export function DeleteAccount() {
  const [asking, setAsking] = useState(false);
  return (
    <section className="delete-account">
      <h2>Delete account</h2>
      <p>Your account is hidden at once and deleted after 30 days. Log in before then to keep it.</p>
      <button type="button" className="button is-danger" onClick={() => setAsking(true)}>
        Delete account
      </button>
      {asking && <DeleteAccountAsk onClose={() => setAsking(false)} />}
    </section>
  );
}

function DeleteAccountAsk({ onClose }: { onClose: () => void }) {
  const logout = useLogout();
  const field = useRef<HTMLInputElement>(null);
  const [problem, setProblem] = useState<string>();
  const wrong = (text: string) => {
    setProblem(text);
    field.current?.select();
    field.current?.focus();
  };

  const remove = useMutation({
    mutationFn: (password: string) => deleteAccount(password, useAuthStore.getState().token ?? ''),
    onSuccess: async ({ delete_after }) => {
      await logout(true);
      const day = new Date(delete_after).toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
      toast(`Your account will be deleted on ${day}. Log in before then to keep it.`, { duration: 10_000 });
    },
    onError: (error) => {
      if (error instanceof ApiError && error.message === 'wrong password') wrong('This password is wrong.');
    },
  });

  const failed = remove.isError && !problem;
  const tooMany = remove.error instanceof ApiError && remove.error.status === 429;
  return (
    <Ask
      title="Delete your account?"
      text="Nobody can see your profile, posts and events from now on. After 30 days we delete them for good, with your messages and photos."
      ok={remove.isPending ? 'Deleting' : 'Delete account'}
      danger
      error={failed ? (tooMany ? 'Too many tries. Wait 10 minutes.' : errorText(remove.error, "Your account wasn't deleted. Try again.")) : undefined}
      onOk={() => {
        if (remove.isPending || remove.isSuccess) return;
        const password = field.current?.value;
        if (!password) return wrong('Enter your password.');
        setProblem(undefined);
        remove.mutate(password);
      }}
      onClose={onClose}
    >
      <p>Events that people joined are cancelled now. They stay cancelled even if you come back.</p>
      <label className="field">
        Password
        <input ref={field} type="password" autoComplete="current-password" data-autofocus {...problemProps('delete-problem', problem)} />
        <FieldProblem id="delete-problem" text={problem} />
      </label>
    </Ask>
  );
}
