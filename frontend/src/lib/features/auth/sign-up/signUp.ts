import { z } from 'zod';
import { bioRule, birthdayRule, nameRule, usernameRule } from '#lib/features/people/edit-profile/rules.ts';
import { codeRule, emailFrom, emailRule, passwordRule } from '#lib/features/auth/fields.ts';
import { BINUS, universityOf } from '#lib/features/auth/universities.ts';

export const rules = {
  terms: z.boolean().refine((ok) => ok, 'Accept the terms to create an account.'),
  facultyId: z.string().min(1, 'Choose your faculty.'),
  facultyLocationId: z.string().min(1, 'Choose your campus.'),
};

/** The university comes from the form at that moment: a rule made before a change would still be the old one. */
export const emailProblem = (email: string, university: string) =>
  emailFrom([universityOf(university)]).safeParse(email).error?.issues[0].message;

export const STEPS = ['Account', 'About you', 'Email code'];

export const fields = z.object({
  university: z.string(),
  name: nameRule,
  username: usernameRule,
  email: emailRule,
  password: passwordRule,
  ...rules,
  gender: z.string(),
  birthdayDate: birthdayRule,
  bio: bioRule,
  code: codeRule,
});

export type Values = z.infer<typeof fields>;
export type Name = keyof Values;

export const NOTHING: Values = {
  university: BINUS.id,
  name: '',
  username: '',
  email: '',
  password: '',
  terms: false,
  facultyId: '',
  facultyLocationId: '',
  gender: 'prefer_not_to_say',
  birthdayDate: '',
  bio: '',
  code: '',
};

export const FIRST: Name[] = ['name', 'username', 'email', 'password', 'terms'];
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
    sessionStorage.setItem(DRAFT, JSON.stringify({ ...values, password: undefined, code: undefined }));
  } catch {
    // Storage is full or turned off. The form works without it.
  }
}

export const forgetDraft = () => sessionStorage.removeItem(DRAFT);
