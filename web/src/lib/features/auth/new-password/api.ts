import type { MessageResponse } from '#lib/features/auth/account.ts';
import { api } from '#lib/platform/api/api.ts';

export interface ChangePasswordParams {
  newPassword: string;
  confirmPassword: string;
}

export interface ForgotPasswordParams {
  email: string;
  code: string;
  newPassword: string;
  confirmPassword: string;
}

export function changePasswordWithOtp(
  params: ChangePasswordParams,
  token: string
): Promise<MessageResponse> {
  return api.put<MessageResponse>(
    '/api/auth/change-password',
    {
      new_password: params.newPassword,
      confirm_password: params.confirmPassword,
    },
    token
  );
}

export function forgotPassword(params: ForgotPasswordParams): Promise<MessageResponse> {
  return api.post<MessageResponse>('/api/auth/forgot-password', {
    email: params.email,
    code: params.code,
    new_password: params.newPassword,
    confirm_password: params.confirmPassword,
  });
}
