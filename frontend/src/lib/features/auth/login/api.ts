import type { AuthSessionResponse } from '#lib/features/auth/account.ts';
import { api } from '#lib/platform/api/api.ts';

export interface LoginParams {
  email: string;
  password: string;
}

export function login(params: LoginParams): Promise<AuthSessionResponse> {
  return api.post<AuthSessionResponse>('/api/auth/login', {
    email: params.email,
    password: params.password,
  });
}
