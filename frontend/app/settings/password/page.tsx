'use client';

import { useMutation } from '@tanstack/react-query';
import { toast } from 'sonner';
import { codeErrorText, NewPasswordForm } from '@/components/auth/NewPasswordForm';
import { Page } from '@/components/layout/Page';
import { changePasswordWithOtp, sendVerification } from '@/lib/services/auth';
import { useAuthStore } from '@/stores/authStore';
import { offWhile } from '@/lib/offWhile';

export default function PasswordPage() {
  const token = useAuthStore((s) => s.token);
  const email = useAuthStore((s) => s.user?.email);
  const send = useMutation({
    mutationFn: () => sendVerification(email!, 'CHANGE_PASSWORD'),
    onSuccess: () => toast('Code sent'),
  });

  return (
    <Page title="Password" back="/settings">
      <div className="edit-profile">
        <p style={{ color: 'var(--sec)' }}>
          We send a code to your BINUS email. You need it to set a new password. Your other devices are logged out.
        </p>
        {send.isSuccess && email ? (
          <NewPasswordForm
            email={email}
            type="CHANGE_PASSWORD"
            save={({ password, again }) => changePasswordWithOtp({ newPassword: password, confirmPassword: again }, token!)}
            onSaved={() => {
              toast('Password changed');
              send.reset();
            }}
          />
        ) : (
          <>
            {send.isError && (
              <p role="alert" className="error-text">
                {codeErrorText(send.error, "Couldn't send the code. Try again.")}
              </p>
            )}
            <button type="button" className="button is-solid" {...offWhile(!email || send.isPending)} onClick={() => send.mutate()}>
              Send the code
            </button>
          </>
        )}
      </div>
    </Page>
  );
}
