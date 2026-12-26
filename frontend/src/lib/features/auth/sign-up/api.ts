import type { AuthSessionResponse } from '#lib/features/auth/account.ts';
import { api } from '#lib/platform/api/api.ts';

export interface RegisterParams {
  name: string;
  username: string;
  email: string;
  password: string;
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
  formData.append('confirm_password', params.password); // the server asks for it twice, the form does not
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

// Public availability probe for the signup form (no token).
export function checkUsernameAvailable(username: string): Promise<{ available: boolean }> {
  return api.get<{ available: boolean }>(
    `/api/auth/username-available?username=${encodeURIComponent(username)}`
  );
}
