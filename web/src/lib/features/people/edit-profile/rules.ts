import { z } from 'zod';

export const nameRule = z
  .string()
  .trim()
  .min(2, 'Name must be at least 2 characters.')
  .refine((name) => [...name].length <= 50, 'Name can have 50 characters at most.');

export const usernameRule = z
  .string()
  .trim()
  .min(3, 'Username must be at least 3 characters.')
  .max(30, 'Username can have 30 characters at most.')
  .regex(/^\w+$/, 'Only letters, numbers and underscores.');

export const bioRule = z
  .string()
  .trim()
  .refine((bio) => [...bio].length <= 160, 'Bio can have 160 characters at most.');

function isOldEnough(day?: string): boolean {
  if (!day) return true;
  const limit = new Date();
  limit.setFullYear(limit.getFullYear() - 17);
  return new Date(day) <= limit;
}

/** May stay empty. */
export const birthdayRule = z
  .string()
  .refine((day) => !day || day >= '1900', 'Check the year.')
  .refine(isOldEnough, 'You must be at least 17 years old.');
