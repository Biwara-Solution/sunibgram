import { z } from 'zod';

export const PASSWORD_RULES = 'At least 10 characters, with an uppercase letter, a lowercase letter and a number.';

export const OLD_CODE = 'This code is wrong or older than 10 minutes. Send a new one.';

// Phones like to start an address with a capital.
export const emailRule = z
  .string()
  .trim()
  .toLowerCase()
  .pipe(z.email('Enter your BINUS email.').endsWith('@binus.ac.id', 'Use an email that ends in @binus.ac.id.'));

export const codeRule = z
  .string()
  .trim()
  .regex(/^\d{6}$/, 'The code has 6 digits.');

export const passwordShape = {
  password: z
    .string()
    .min(10, PASSWORD_RULES)
    .max(72, 'A password can have 72 characters at most.')
    .regex(/[A-Z]/, PASSWORD_RULES)
    .regex(/[a-z]/, PASSWORD_RULES)
    .regex(/\d/, PASSWORD_RULES),
  again: z.string(),
};

export interface PasswordValues {
  password: string;
  again: string;
}

export const samePasswords = (v: PasswordValues) => v.password === v.again;

export const NOT_SAME = { path: ['again'], message: 'The two passwords are not the same.' };
