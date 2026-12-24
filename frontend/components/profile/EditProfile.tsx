'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { useEffect, useState } from 'react';
import { FormProvider, useForm, useWatch } from 'react-hook-form';
import { toast } from 'sonner';
import { z } from 'zod';
import { FieldHint, hintProps } from '@/components/shared/FieldProblem';
import { Ask, Modal } from '@/components/ui/Modal';
import { useFacultyLocations } from '@/hooks/useFacultyLocations';
import { useUpdateProfile } from '@/hooks/useUpdateProfile';
import { ApiError } from '@/lib/api';
import { errorText } from '@/lib/errorText';
import type { UserProfile } from '@/lib/services/profile';
import { lockedUntil, NameFields, nameRules, useUsernameFree, type NameValues } from './NameFields';
import { PhotoField, type PickedPhoto } from './PhotoField';
import { bioRule, birthdayRule } from './rules';
import { offWhile } from '@/lib/offWhile';

const fields = z.object({
  bio: bioRule,
  birthdayDate: birthdayRule,
  facultyLocationId: z.string(),
});

type Values = NameValues & z.infer<typeof fields>;

export function EditProfile({ profile, onClose }: { profile: UserProfile; onClose: () => void }) {
  const save = useUpdateProfile();
  const [photo, setPhoto] = useState<PickedPhoto | 'removed'>();
  const [leaving, setLeaving] = useState(false);
  const { data: campuses = [], isError: noCampuses, refetch } = useFacultyLocations();

  const form = useForm<Values>({
    resolver: zodResolver(nameRules(profile).extend(fields.shape)),
    mode: 'onTouched',
    defaultValues: {
      name: profile.name ?? '',
      username: profile.username,
      bio: profile.bio ?? '',
      birthdayDate: profile.birthday_date ?? '',
      facultyLocationId: String(profile.faculty_location?.id ?? ''),
    },
  });

  const {
    register,
    handleSubmit,
    control,
    setError,
    formState: { errors, dirtyFields, isDirty },
  } = form;
  const [username, bio] = useWatch({ control, name: ['username', 'bio'] });
  const free = useUsernameFree(username, profile.username).data;
  const campusLock = lockedUntil(profile.faculty_location_change_available_at);
  const url = photo === 'removed' ? null : photo?.url ?? profile.avatar;
  const changed = isDirty || !!photo;

  useEffect(() => {
    if (photo && photo !== 'removed') return () => URL.revokeObjectURL(photo.url);
  }, [photo]);

  const close = () => (changed && !save.isPending ? setLeaving(true) : onClose());

  const submit = (values: Values) =>
    save.mutate(
      {
        // Only what changed, so another field never uses up its once-a-week change.
        name: dirtyFields.name ? values.name : undefined,
        username: dirtyFields.username ? values.username : undefined,
        bio: dirtyFields.bio ? values.bio : undefined,
        birthdayDate: (dirtyFields.birthdayDate && values.birthdayDate) || undefined,
        clearBirthday: (dirtyFields.birthdayDate && !values.birthdayDate) || undefined,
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
            {...offWhile(!changed || save.isPending || free === false)}
          >
            {save.isError && !errors.username ? 'Save again' : 'Save changes'}
          </button>
        </>
      }
    >
      <form id="edit-profile" className="edit-profile" noValidate onSubmit={handleSubmit(submit)}>
        <PhotoField
          username={profile.username}
          url={url}
          onPick={setPhoto}
          onRemove={() => setPhoto(profile.avatar ? 'removed' : undefined)}
        />

        <FormProvider {...form}>
          <NameFields profile={profile} />
        </FormProvider>

        <label className="field">
          Bio
          <textarea {...register('bio')} {...hintProps('bio-hint', errors.bio)} rows={3} />
          <FieldHint id="bio-hint" text={`${160 - [...bio].length} characters left.`} error={errors.bio?.message} />
        </label>

        <label className="field">
          Birthday
          <input type="date" {...register('birthdayDate')} {...hintProps('birthday-hint', errors.birthdayDate)} />
          <FieldHint id="birthday-hint" text="Only you can see this." error={errors.birthdayDate?.message} />
        </label>

        <label className="field">
          Campus
          {/* The key fills in the saved campus when the list arrives. */}
          <select key={campuses.length} {...register('facultyLocationId')} {...hintProps('campus-hint')} disabled={!!campusLock}>
            {!profile.faculty_location && <option value="">Choose a campus</option>}
            {campuses.map((campus) => (
              <option key={campus.id} value={String(campus.id)}>
                {campus.name}
              </option>
            ))}
          </select>
          <FieldHint
            id="campus-hint"
            text={campusLock ? `You can change this again on ${campusLock}.` : 'You can change this once every 6 months.'}
          />
        </label>
        {noCampuses && campuses.length === 0 && (
          <p role="alert" className="error-text">
            Couldn&apos;t load the campuses.{' '}
            <button type="button" className="link" onClick={() => void refetch()}>
              Try again
            </button>
          </p>
        )}

        {profile.faculty && (
          <label className="field">
            Faculty
            <input value={profile.faculty.faculty_name} readOnly {...hintProps('faculty-hint')} />
            <FieldHint id="faculty-hint" text="Set from your student account. Ask support if it is wrong." />
          </label>
        )}
      </form>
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
