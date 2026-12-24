'use client';

import { useQuery } from '@tanstack/react-query';
import { useFormContext, useWatch } from 'react-hook-form';
import { z } from 'zod';
import { checkUsernameAvailable } from '@/lib/services/auth';
import type { UserProfile } from '@/lib/services/profile';
import { parseTime } from '@/lib/utils';
import { FieldHint, hintProps } from '@/components/shared/FieldProblem';

export interface NameValues {
  name: string;
  username: string;
}

const newUsername = z
  .string()
  .trim()
  .min(3, 'Username must be at least 3 characters.')
  .max(30, 'Username can have 30 characters at most.')
  .regex(/^\w+$/, 'Only letters, numbers and underscores.');

export const nameRules = (profile: UserProfile) =>
  z.object({
    name: z.string().trim().min(2, 'Name must be at least 2 characters.').max(50, 'Name can have 50 characters at most.'),
    // Some older usernames have a dot in them. Those may stay.
    username: z.literal(profile.username).or(newUsername),
  });

/** The day a locked field opens again, or nothing when it can change now. */
export function lockedUntil(time?: string | null): string | undefined {
  const day = time && parseTime(time);
  if (!day || day < new Date()) return undefined;
  return day.toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
}

/** False when someone else has it, undefined while that is not known. */
export function useUsernameFree(username: string, current: string) {
  const wants = username.trim();
  return useQuery({
    queryKey: ['username-available', wants],
    queryFn: async ({ signal }) => {
      // Waits for a pause in the typing.
      await new Promise((done) => setTimeout(done, 400));
      signal.throwIfAborted();
      return (await checkUsernameAvailable(wants)).available;
    },
    enabled: wants !== current && newUsername.safeParse(wants).success,
    retry: false,
    staleTime: 30_000,
  }).data;
}

/** Display name and username, inside a FormProvider. */
export function NameFields({ profile }: { profile: UserProfile }) {
  const {
    register,
    control,
    formState: { errors },
  } = useFormContext<NameValues>();
  const free = useUsernameFree(useWatch({ control, name: 'username' }), profile.username);
  const nameLock = lockedUntil(profile.name_change_available_at);
  const usernameLock = lockedUntil(profile.username_change_available_at);

  return (
    <>
      <label className="field">
        Display name
        <input {...register('name')} {...hintProps('name-hint', errors.name)} autoComplete="name" readOnly={!!nameLock} />
        <FieldHint
          id="name-hint"
          text={nameLock ? `You can change this again on ${nameLock}.` : 'You can change this once a week.'}
          error={errors.name?.message}
        />
      </label>

      <label className="field">
        Username
        <input
          {...register('username')}
          {...hintProps('username-hint', errors.username)}
          autoComplete="off"
          autoCapitalize="none"
          spellCheck={false}
          readOnly={!!usernameLock}
        />
        <FieldHint
          id="username-hint"
          text={
            usernameLock
              ? `You can change this again on ${usernameLock}.`
              : free
                ? 'Username available.'
                : 'Letters, numbers and underscores. Once a week.'
          }
          error={errors.username?.message ?? (free === false ? 'Someone already has this username.' : undefined)}
        />
      </label>
    </>
  );
}
