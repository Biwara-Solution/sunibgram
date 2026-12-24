import type { Metadata } from 'next';
import { ForgotPassword } from '@/components/auth/ForgotPassword';

export const metadata: Metadata = { title: 'Reset your password' };

export default function ForgotPasswordPage() {
  return <ForgotPassword />;
}
