import { api } from '../api.ts';

export type VerificationType = 'REGISTER' | 'FORGOT_PASSWORD' | 'CHANGE_PASSWORD';

export interface AuthSessionResponse {
  /** Null when the account is made but no session could be opened. */
  access_token: string | null;
  /** The account was about to be deleted, and this login kept it. */
  kept?: boolean;
}

export interface MessageResponse {
  message: string;
}

export interface RegisterParams {
  name: string;
  username: string;
  email: string;
  password: string;
  confirmPassword: string;
  gender: string;
  birthdayDate?: string;
  facultyId: number | string;
  facultyLocationId: number | string;
  avatar?: File;
  bio?: string;
  agreeToTerms: boolean;
  /** From the email, already verified. */
  code: string;
}

export interface LoginParams {
  email: string;
  password: string;
}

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

function appendOptionalString(formData: FormData, key: string, value?: string | number): void {
  if (value !== undefined && value !== '') {
    formData.append(key, String(value));
  }
}

export function register(params: RegisterParams): Promise<AuthSessionResponse> {
  const formData = new FormData();
  formData.append('name', params.name);
  formData.append('username', params.username);
  formData.append('email', params.email);
  formData.append('password', params.password);
  formData.append('confirm_password', params.confirmPassword);
  formData.append('gender', params.gender);
  appendOptionalString(formData, 'birthday_date', params.birthdayDate);
  formData.append('faculty_id', String(params.facultyId));
  formData.append('faculty_location_id', String(params.facultyLocationId));
  appendOptionalString(formData, 'bio', params.bio);
  formData.append('terms_accepted', params.agreeToTerms ? 'true' : 'false');

  formData.append('code', params.code);

  if (params.avatar) {
    formData.append('avatar', params.avatar);
  }

  return api.post<AuthSessionResponse>('/api/auth/register', formData);
}

export function login(params: LoginParams): Promise<AuthSessionResponse> {
  return api.post<AuthSessionResponse>('/api/auth/login', {
    email: params.email,
    password: params.password,
  });
}

/** The cookie says which session ends, so this works with an old access token too. */
export function logout(): Promise<MessageResponse> {
  return api.post<MessageResponse>('/api/auth/logout');
}

/** Hides the account now and ends every session. Logging in before `delete_after` keeps it. */
export function deleteAccount(password: string, token: string): Promise<{ delete_after: string }> {
  return api.delete('/api/auth/account', token, { password });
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

// Public availability probe for the signup form (no token).
export function checkUsernameAvailable(username: string): Promise<{ available: boolean }> {
  return api.get<{ available: boolean }>(
    `/api/auth/username-available?username=${encodeURIComponent(username)}`
  );
}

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
