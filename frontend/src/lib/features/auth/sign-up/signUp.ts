import { z } from 'zod';
import { bioRule, birthdayRule, nameRule, usernameRule } from '#lib/features/people/edit-profile/rules.ts';
import { codeRule, emailRule, NOT_SAME, passwordShape, samePasswords } from '#lib/features/auth/fields.ts';

export const rules = {
  terms: z.boolean().refine((ok) => ok, 'Accept the terms to create an account.'),
  facultyId: z.string().min(1, 'Choose your faculty.'),
  facultyLocationId: z.string().min(1, 'Choose your campus.'),
};

export const fields = z
  .object({
    name: nameRule,
    username: usernameRule,
    email: emailRule,
    ...passwordShape,
    ...rules,
    gender: z.string(),
    birthdayDate: birthdayRule,
    bio: bioRule,
    code: codeRule,
  })
  .refine(samePasswords, NOT_SAME);

export type Values = z.infer<typeof fields>;
export type Name = keyof Values;

export const NOTHING: Values = {
  name: '',
  username: '',
  email: '',
  password: '',
  again: '',
  terms: false,
  facultyId: '',
  facultyLocationId: '',
  gender: 'prefer_not_to_say',
  birthdayDate: '',
  bio: '',
  code: '',
};

export const FIRST: Name[] = ['name', 'username', 'email', 'password', 'again', 'terms'];
export const SECOND: Name[] = ['facultyId', 'facultyLocationId', 'gender', 'birthdayDate', 'bio'];

// What was typed survives a reload of this tab. Never the password.
const DRAFT = 'signup-draft';

export function readDraft(): Partial<Values> {
  try {
    return JSON.parse(sessionStorage.getItem(DRAFT) ?? '{}') as Partial<Values>;
  } catch {
    return {};
  }
}

export function keepDraft(values: Values) {
  try {
    sessionStorage.setItem(
      DRAFT,
      JSON.stringify({ ...values, password: undefined, again: undefined, code: undefined }),
    );
  } catch {
    // Storage is full or turned off. The form works without it.
  }
}

export const forgetDraft = () => sessionStorage.removeItem(DRAFT);
