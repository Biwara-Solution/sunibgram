import { mapProfile, type UserProfile, type BackendProfileResponse } from '#lib/features/people/profile.ts';
import { api } from '#lib/platform/api/api.ts';

export interface UpdateProfileParams {
  name?: string;
  username?: string;
  avatar?: File | null;
  bio?: string;
  facultyLocationId?: number | string;
  clearAvatar?: boolean;
  birthdayDate?: string;
  clearBirthday?: boolean;
}

function appendOptionalString(formData: FormData, key: string, value?: string | number | boolean): void {
  if (value !== undefined) {
    formData.append(key, String(value));
  }
}

export async function updateMyProfile(
  params: UpdateProfileParams,
  token: string
): Promise<UserProfile> {
  const formData = new FormData();
  appendOptionalString(formData, 'name', params.name);
  appendOptionalString(formData, 'username', params.username);
  appendOptionalString(formData, 'bio', params.bio);
  appendOptionalString(formData, 'faculty_location_id', params.facultyLocationId);
  appendOptionalString(formData, 'clear_avatar', params.clearAvatar);
  appendOptionalString(formData, 'birthday_date', params.birthdayDate);
  appendOptionalString(formData, 'clear_birthday', params.clearBirthday);

  if (params.avatar) {
    formData.append('avatar', params.avatar);
  }

  const raw = await api.put<BackendProfileResponse>('/api/profile/me', formData, token);
  return mapProfile(raw);
}
