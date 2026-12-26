import { z } from 'zod';
import { UNIVERSITIES, type University } from './universities.ts';

export const PASSWORD_RULES = 'At least 10 characters, with an uppercase letter, a lowercase letter and a number.';

export const OLD_CODE = 'This code is wrong or older than 10 minutes. Send a new one.';

export const emailFrom = (universities: University[]) => {
  const endings = universities.map(({ ending }) => ending);
  return (
    z
      .string()
      .trim()
      // Phones like to start an address with a capital.
      .toLowerCase()
      .pipe(
        z
          .email('Enter your university email.')
          .refine(
            (email) => endings.some((ending) => email.endsWith(ending)),
            `Use an email that ends in ${endings.join(' or ')}.`,
          ),
      )
  );
};
export const emailRule = emailFrom(UNIVERSITIES);

export const codeRule = z
  .string()
  .trim()
  .regex(/^\d{6}$/, 'The code has 6 digits.');

export const passwordRule = z
  .string()
  .min(10, PASSWORD_RULES)
  .max(72, 'A password can have 72 characters at most.')
  .regex(/[A-Z]/, PASSWORD_RULES)
  .regex(/[a-z]/, PASSWORD_RULES)
  .regex(/\d/, PASSWORD_RULES);
