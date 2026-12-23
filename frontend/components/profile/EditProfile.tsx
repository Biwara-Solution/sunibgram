'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { useQuery } from '@tanstack/react-query';
import { useEffect, useRef, useState } from 'react';
import { useForm, useWatch } from 'react-hook-form';
import { toast } from 'sonner';
import { z } from 'zod';
import { Avatar } from '@/components/shared/Avatar';
import { Ask, Modal } from '@/components/ui/Modal';
import { useFacultyLocations } from '@/hooks/useFacultyLocations';
import { useUpdateProfile } from '@/hooks/useUpdateProfile';
import { ApiError } from '@/lib/api';
import { errorText } from '@/lib/errorText';
import { checkUsernameAvailable } from '@/lib/services/auth';
import type { UserProfile } from '@/lib/services/profile';
import { parseTime } from '@/lib/utils';
import { ImageCropModal } from './ImageCropModal';

function isOldEnough(day?: string): boolean {
  if (!day) return true;
  const limit = new Date();
  limit.setFullYear(limit.getFullYear() - 17);
  return new Date(day) <= limit;
}

const newUsername = z
  .string()
  .trim()
  .min(3, 'Username must be at least 3 characters.')
  .max(30, 'Username can have 30 characters at most.')
  .regex(/^\w+$/, 'Only letters, numbers and underscores.');

const fields = z.object({
  name: z.string().trim().min(2, 'Name must be at least 2 characters.').max(50, 'Name can have 50 characters at most.'),
  username: z.string(),
  bio: z.string().trim().max(160, 'Bio can have 160 characters at most.'),
  birthdayDate: z.string().refine(isOldEnough, 'You must be at least 17 years old.'),
  facultyLocationId: z.string(),
});

type Values = z.infer<typeof fields>;

/** The day a locked field opens again, or nothing when it can change now. */
function lockedUntil(time?: string | null): string | undefined {
  const day = time && parseTime(time);
  if (!day || day < new Date()) return undefined;
  return day.toLocaleDateString('en-GB', { day: 'numeric', month: 'long', year: 'numeric' });
}

function useUsernameCheck(username: string, enabled: boolean) {
  return useQuery({
    queryKey: ['username-available', username],
    queryFn: async ({ signal }) => {
      // Waits for a pause in the typing.
      await new Promise((done) => setTimeout(done, 400));
      signal.throwIfAborted();
      return (await checkUsernameAvailable(username)).available;
    },
    enabled,
    retry: false,
    staleTime: 30_000,
  }).data;
}

export function EditProfile({ profile, onClose }: { profile: UserProfile; onClose: () => void }) {
  const save = useUpdateProfile();
  const file = useRef<HTMLInputElement>(null);
  const [photo, setPhoto] = useState<{ file: File; url: string } | 'removed'>();
  const [crop, setCrop] = useState<{ src: string; name: string }>();
  const [leaving, setLeaving] = useState(false);
  const { data: campuses = [] } = useFacultyLocations();

  const {
    register,
    handleSubmit,
    control,
    setError,
    formState: { errors, dirtyFields, isDirty },
  } = useForm<Values>({
    // Some older usernames have a dot in them. Those may stay.
    resolver: zodResolver(fields.extend({ username: z.literal(profile.username).or(newUsername) })),
    mode: 'onTouched',
    defaultValues: {
      name: profile.name ?? '',
      username: profile.username,
      bio: profile.bio ?? '',
      birthdayDate: profile.birthday_date ?? '',
      facultyLocationId: String(profile.faculty_location?.id ?? ''),
    },
  });

  const [username, bio] = useWatch({ control, name: ['username', 'bio'] });
  const wants = username.trim();
  const free = useUsernameCheck(wants, wants !== profile.username && newUsername.safeParse(wants).success);
  const nameLock = lockedUntil(profile.name_change_available_at);
  const usernameLock = lockedUntil(profile.username_change_available_at);
  const campusLock = lockedUntil(profile.faculty_location_change_available_at);
  const url = photo === 'removed' ? null : photo?.url ?? profile.avatar;
  const changed = isDirty || !!photo;

  useEffect(() => {
    if (photo && photo !== 'removed') return () => URL.revokeObjectURL(photo.url);
  }, [photo]);
  useEffect(() => {
    if (crop) return () => URL.revokeObjectURL(crop.src);
  }, [crop]);

  const close = () => (changed && !save.isPending ? setLeaving(true) : onClose());

  const submit = (values: Values) =>
    save.mutate(
      {
        // Only what changed, so another field never uses up its once-a-week change.
        name: dirtyFields.name ? values.name : undefined,
        username: dirtyFields.username ? values.username : undefined,
        bio: dirtyFields.bio ? values.bio : undefined,
        birthdayDate: (dirtyFields.birthdayDate && values.birthdayDate) || undefined,
        facultyLocationId: (dirtyFields.facultyLocationId && values.facultyLocationId) || undefined,
        avatar: photo && photo !== 'removed' ? photo.file : undefined,
        clearAvatar: photo === 'removed' || undefined,
      },
      {
        onSuccess: () => {
          toast('Profile saved');
          onClose();
        },
        onError: (error) => {
          if (error instanceof ApiError && error.message === 'username already taken') {
            setError('username', { message: 'Someone already has this username.' }, { shouldFocus: true });
          }
        },
      },
    );

  const hint = (id: string, text: string, error?: string) => (
    <small id={id} role={error ? 'alert' : undefined} className={error ? 'error-text' : undefined}>
      {error ?? text}
    </small>
  );
  const field = (id: string, error?: unknown) => ({
    'aria-describedby': id,
    'aria-invalid': error ? true : undefined,
  });

  return (
    <Modal
      title="Edit profile"
      closeLabel="Cancel"
      width={480}
      onClose={close}
      footer={
        <>
          {save.isError && !errors.username && (
            <p role="alert" className="error-text">
              {errorText(save.error, 'Your changes were not saved. Try again.')}
            </p>
          )}
          <button
            type="submit"
            form="edit-profile"
            className="button is-solid"
            style={{ width: '100%' }}
            disabled={!changed || save.isPending || free === false}
          >
            {save.isError && !errors.username ? 'Save again' : 'Save changes'}
          </button>
        </>
      }
    >
      <form id="edit-profile" className="edit-profile" noValidate onSubmit={handleSubmit(submit)}>
        <div className="edit-photo">
          <Avatar username={profile.username} avatarUrl={url} size={64} />
          <button type="button" className="button is-small" onClick={() => file.current?.click()}>
            {url ? 'Change photo' : 'Add a photo'}
          </button>
          {url && (
            <button type="button" className="button is-small is-plain" onClick={() => setPhoto(profile.avatar ? 'removed' : undefined)}>
              Remove
            </button>
          )}
          <input
            ref={file}
            type="file"
            hidden
            accept="image/jpeg,image/png,image/webp"
            onChange={(e) => {
              const picked = e.target.files?.[0];
              e.target.value = '';
              if (picked) setCrop({ src: URL.createObjectURL(picked), name: picked.name });
            }}
          />
        </div>

        <label className="field">
          Display name
          <input {...register('name')} {...field('name-hint', errors.name)} autoComplete="name" readOnly={!!nameLock} />
          {hint('name-hint', nameLock ? `You can change this again on ${nameLock}.` : 'You can change this once a week.', errors.name?.message)}
        </label>

        <label className="field">
          Username
          <input
            {...register('username')}
            {...field('username-hint', errors.username)}
            autoComplete="off"
            autoCapitalize="none"
            spellCheck={false}
            readOnly={!!usernameLock}
          />
          {hint(
            'username-hint',
            usernameLock
              ? `You can change this again on ${usernameLock}.`
              : free
                ? 'Username available.'
                : 'Letters, numbers and underscores. Once a week.',
            errors.username?.message ?? (free === false ? 'Someone already has this username.' : undefined),
          )}
        </label>

        <label className="field">
          Bio
          <textarea {...register('bio')} {...field('bio-hint', errors.bio)} rows={3} />
          {hint('bio-hint', `${160 - [...bio].length} characters left.`, errors.bio?.message)}
        </label>

        <label className="field">
          Birthday
          <input type="date" {...register('birthdayDate')} {...field('birthday-hint', errors.birthdayDate)} />
          {hint('birthday-hint', 'Only you can see this.', errors.birthdayDate?.message)}
        </label>

        <label className="field">
          Campus
          <select {...register('facultyLocationId')} {...field('campus-hint')} disabled={!!campusLock}>
            {!profile.faculty_location && <option value="">Choose a campus</option>}
            {campuses.map((campus) => (
              <option key={campus.id} value={String(campus.id)}>
                {campus.name}
              </option>
            ))}
          </select>
          {hint(
            'campus-hint',
            campusLock ? `You can change this again on ${campusLock}.` : 'You can change this once every 6 months.',
          )}
        </label>

        {profile.faculty && (
          <label className="field">
            Faculty
            <input value={profile.faculty.faculty_name} readOnly {...field('faculty-hint')} />
            {hint('faculty-hint', 'Set from your student account. Ask support if it is wrong.')}
          </label>
        )}
      </form>
      {crop && (
        <ImageCropModal
          imageSrc={crop.src}
          filename={crop.name}
          aspect={1}
          onComplete={(cropped, preview) => {
            setPhoto({ file: cropped, url: preview });
            setCrop(undefined);
          }}
          onClose={() => setCrop(undefined)}
        />
      )}
      {leaving && (
        <Ask
          danger
          title="Discard your changes?"
          text="They are not saved yet."
          ok="Discard"
          onOk={onClose}
          onClose={() => setLeaving(false)}
        />
      )}
    </Modal>
  );
}
