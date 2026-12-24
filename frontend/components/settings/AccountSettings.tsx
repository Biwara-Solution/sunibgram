'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { FormProvider, useForm, useWatch } from 'react-hook-form';
import { toast } from 'sonner';
import { Page } from '@/components/layout/Page';
import { NameFields, nameRules, useUsernameFree, type NameValues } from '@/components/profile/NameFields';
import { FieldHint, hintProps } from '@/components/shared/FieldProblem';
import { useMyProfile } from '@/hooks/useMyProfile';
import { useUpdateProfile } from '@/hooks/useUpdateProfile';
import { ApiError } from '@/lib/api';
import { errorText } from '@/lib/errorText';
import type { UserProfile } from '@/lib/services/profile';
import { useAuthStore } from '@/stores/authStore';
import { DeleteAccount } from './DeleteAccount';
import { Loaded } from './Loaded';
import { offWhile } from '@/lib/offWhile';

export function AccountSettings() {
  const profile = useMyProfile();
  return (
    <Page title="Account" back="/settings">
      <Loaded query={profile}>{(me) => <AccountForm profile={me} />}</Loaded>
      <DeleteAccount />
    </Page>
  );
}

function AccountForm({ profile }: { profile: UserProfile }) {
  const save = useUpdateProfile();
  const email = useAuthStore((s) => s.user?.email);
  const form = useForm<NameValues>({
    resolver: zodResolver(nameRules(profile)),
    mode: 'onTouched',
    // What is saved elsewhere, in Edit profile, shows here too.
    values: { name: profile.name ?? '', username: profile.username },
    resetOptions: { keepDirtyValues: true },
  });
  const { dirtyFields, errors, isDirty } = form.formState;
  const free = useUsernameFree(useWatch({ control: form.control, name: 'username' }), profile.username).data;

  const submit = (values: NameValues) =>
    save.mutate(
      {
        // Only what changed, so the other field never uses up its once-a-week change.
        name: dirtyFields.name ? values.name : undefined,
        username: dirtyFields.username ? values.username : undefined,
      },
      {
        onSuccess: () => {
          form.reset(values);
          toast('Account saved');
        },
        onError: (error) => {
          if (error instanceof ApiError && error.message === 'username already taken') {
            form.setError('username', { message: 'Someone already has this username.' }, { shouldFocus: true });
          }
        },
      },
    );

  return (
    <form className="edit-profile" noValidate onSubmit={form.handleSubmit(submit)}>
      <FormProvider {...form}>
        <NameFields profile={profile} />
      </FormProvider>
      <label className="field">
        Email
        <input type="email" value={profile.email ?? email ?? ''} disabled {...hintProps('email-hint')} />
        <FieldHint id="email-hint" text="Verified. It cannot be changed." />
      </label>
      {save.isError && !errors.username && (
        <p role="alert" className="error-text">
          {errorText(save.error, 'Your changes were not saved. Try again.')}
        </p>
      )}
      <button type="submit" className="button is-solid" {...offWhile(!isDirty || save.isPending || free === false)}>
        Save changes
      </button>
    </form>
  );
}
