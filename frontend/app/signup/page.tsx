import type { Metadata } from 'next';
import { Suspense } from 'react';
import { AuthPage } from '@/components/auth/AuthPage';
import { Signup } from '@/components/auth/Signup';

export const metadata: Metadata = { title: 'Create your account' };

export default function SignupPage() {
  return (
    <Suspense
      fallback={
        <AuthPage title="Create your account" text="You need an email that ends in @binus.ac.id." step="Step 1 of 3">
          {null}
        </AuthPage>
      }
    >
      <Signup />
    </Suspense>
  );
}
