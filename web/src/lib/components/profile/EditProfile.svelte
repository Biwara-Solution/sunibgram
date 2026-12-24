<script lang="ts">
  import { createForm } from '@tanstack/svelte-form';
  import { untrack } from 'svelte';
  import { toast } from 'svelte-sonner';
  import { isCode } from '#lib/api.ts';
  import { focusWrong, problemOf, textProps } from '#lib/components/auth/form.ts';
  import FieldHint from '#lib/components/shared/FieldHint.svelte';
  import { hintProps } from '#lib/components/shared/fieldProblem.ts';
  import Ask from '#lib/components/ui/Ask.svelte';
  import Modal from '#lib/components/ui/Modal.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useFacultyLocations } from '#lib/hooks/useFacultyLocations.svelte.ts';
  import { useUpdateProfile } from '#lib/hooks/useUpdateProfile.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import type { UserProfile } from '#lib/services/profile.ts';
  import NameFields from './NameFields.svelte';
  import PhotoField from './PhotoField.svelte';
  import { lockedUntil, useUsernameFree } from './nameFields.svelte.ts';
  import type { PickedPhoto } from './photoField.ts';
  import { bioRule, birthdayRule } from './rules.ts';

  let { profile, onClose }: { profile: UserProfile; onClose: () => void } = $props();
  const save = useUpdateProfile();
  let photo = $state<PickedPhoto | 'removed'>();
  let leaving = $state(false);
  /** The username that the server refused. */
  let taken = $state<string>();
  let element: HTMLFormElement;
  const campusList = useFacultyLocations();
  const campuses = $derived(campusList.data ?? []);

  // What the profile was when the window opened, so a reload of it does not undo what is typed.
  const saved = untrack(() => ({
    name: profile.name ?? '',
    username: profile.username,
    bio: profile.bio ?? '',
    birthdayDate: profile.birthday_date ?? '',
    facultyLocationId: String(profile.faculty_location?.id ?? ''),
  }));

  const form = createForm(() => ({
    defaultValues: saved,
    canSubmitWhenInvalid: true,
    onSubmitInvalid: () => void focusWrong(element),
    onSubmit: ({ value }) => {
      // Only what changed, so another field never uses up its once-a-week change.
      const changed = <K extends keyof typeof saved>(key: K) => (value[key] !== saved[key] ? value[key] : undefined);
      const birthday = changed('birthdayDate');
      taken = undefined;
      save.mutate(
        {
          name: changed('name')?.trim(),
          username: changed('username')?.trim(),
          bio: changed('bio')?.trim(),
          birthdayDate: birthday || undefined,
          clearBirthday: birthday === '' || undefined,
          facultyLocationId: changed('facultyLocationId') || undefined,
          avatar: photo && photo !== 'removed' ? photo.file : undefined,
          clearAvatar: photo === 'removed' || undefined,
        },
        {
          onSuccess: () => {
            toast('Profile saved');
            onClose();
          },
          onError: (error) => {
            if (isCode(error, 'username_taken')) {
              taken = value.username;
              void focusWrong(element);
            }
          },
        },
      );
    },
  }));

  const values = form.useSelector((state) => state.values);
  const sent = form.useSelector((state) => state.submissionAttempts > 0);
  const available = useUsernameFree(
    () => values.current.username,
    () => profile.username,
  );
  const free = $derived(available.data);
  const isTaken = $derived(taken !== undefined && values.current.username === taken);
  const campusLock = $derived(lockedUntil(profile.faculty_location_change_available_at));
  const url = $derived(photo === 'removed' ? null : (photo?.url ?? profile.avatar));
  const changed = $derived(
    !!photo || (Object.keys(saved) as (keyof typeof saved)[]).some((key) => values.current[key] !== saved[key]),
  );
  $effect(() => {
    if (photo && photo !== 'removed') {
      const { url } = photo;
      return () => URL.revokeObjectURL(url);
    }
  });
  const close = () => (changed && !save.isPending ? (leaving = true) : onClose());
</script>

<Modal title="Edit profile" closeLabel="Cancel" width={480} onClose={close}>
  {#snippet footer()}
    {#if save.isError && !isTaken}
      <p role="alert" class="error-text">
        {errorText(save.error, 'Your changes were not saved. Try again.')}
      </p>
    {/if}
    <button
      type="submit"
      form="edit-profile"
      class="button is-solid"
      style:width="100%"
      {...offWhile(!changed || save.isPending || free === false)}
    >
      {save.isError && !isTaken ? 'Save again' : 'Save changes'}
    </button>
  {/snippet}
  <form
    bind:this={element}
    id="edit-profile"
    class="edit-profile"
    novalidate
    onsubmit={(e) => {
      e.preventDefault();
      void form.handleSubmit();
    }}
  >
    <PhotoField
      username={profile.username}
      {url}
      onPick={(value) => (photo = value)}
      onRemove={() => (photo = profile.avatar ? 'removed' : undefined)}
    />
    <NameFields {form} {profile} {taken} sent={sent.current} />
    <form.Field name="bio" validators={{ onChange: bioRule }}>
      {#snippet children(field)}
        {const wrong = $derived(problemOf(field, sent.current))}
        <label class="field">
          Bio
          <textarea {...textProps(field)} {...hintProps('bio-hint', wrong)} rows={3}></textarea>
          <FieldHint id="bio-hint" text={`${160 - [...field.state.value].length} characters left.`} error={wrong} />
        </label>
      {/snippet}
    </form.Field>
    <form.Field name="birthdayDate" validators={{ onChange: birthdayRule }}>
      {#snippet children(field)}
        {const wrong = $derived(problemOf(field, sent.current))}
        <label class="field">
          Birthday
          <input type="date" {...textProps(field)} {...hintProps('birthday-hint', wrong)} />
          <FieldHint id="birthday-hint" text="Only you can see this." error={wrong} />
        </label>
      {/snippet}
    </form.Field>
    <form.Field name="facultyLocationId">
      {#snippet children(field)}
        <label class="field">
          Campus
          <select {...textProps(field)} {...hintProps('campus-hint')} disabled={!!campusLock}>
            {#if !profile.faculty_location}
              <option value="">Choose a campus</option>
            {/if}
            {#each campuses as campus (campus.id)}
              <option value={String(campus.id)}>{campus.name}</option>
            {/each}
          </select>
          <FieldHint
            id="campus-hint"
            text={campusLock ? `You can change this again on ${campusLock}.` : 'You can change this once every 6 months.'}
          />
        </label>
      {/snippet}
    </form.Field>
    {#if campusList.isError && campuses.length === 0}
      <p role="alert" class="error-text">
        Couldn't load the campuses.
        <button type="button" class="link" onclick={() => void campusList.refetch()}>Try again</button>
      </p>
    {/if}
    {#if profile.faculty}
      <label class="field">
        Faculty
        <input value={profile.faculty.faculty_name} readonly {...hintProps('faculty-hint')} />
        <FieldHint id="faculty-hint" text="Set from your student account. Ask support if it is wrong." />
      </label>
    {/if}
  </form>
  {#if leaving}
    <Ask
      danger
      title="Discard your changes?"
      text="They are not saved yet."
      ok="Discard"
      onOk={onClose}
      onClose={() => (leaving = false)}
    />
  {/if}
</Modal>
