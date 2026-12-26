import type { MessageResponse } from '#lib/features/auth/account.ts';
import { api } from '#lib/platform/api/api.ts';

export type VerificationType = 'REGISTER' | 'FORGOT_PASSWORD' | 'CHANGE_PASSWORD';

export function sendVerification(
  email: string,
  type: VerificationType
): Promise<MessageResponse> {
  return api.post<MessageResponse>('/api/verification/send', { email, type });
}

export function verifyVerification(
  email: string,
  code: string,
  type: VerificationType
): Promise<MessageResponse> {
  return api.post<MessageResponse>('/api/verification/verify', { email, code, type });
}
