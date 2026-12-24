<script lang="ts">
  import { createForm } from '@tanstack/svelte-form';
  import { toast } from 'svelte-sonner';
  import { isCode } from '#lib/api.ts';
  import { focusWrong } from '#lib/components/auth/form.ts';
  import NameFields from '#lib/components/profile/NameFields.svelte';
  import { useUsernameFree } from '#lib/components/profile/nameFields.svelte.ts';
  import FieldHint from '#lib/components/shared/FieldHint.svelte';
  import { hintProps } from '#lib/components/shared/fieldProblem.ts';
  import Problem from '#lib/components/ui/Problem.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useUpdateProfile } from '#lib/hooks/useUpdateProfile.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import type { UserProfile } from '#lib/services/profile.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';

  let { profile }: { profile: UserProfile } = $props();
  const save = useUpdateProfile();
  let element: HTMLFormElement;
  /** The username that the server refused. */
  let taken = $state<string>();
  // What is saved elsewhere, in Edit profile, shows here too.
  let saved = $derived({ name: profile.name ?? '', username: profile.username });

  const form = createForm(() => ({
    defaultValues: saved,
    canSubmitWhenInvalid: true,
    onSubmitInvalid: () => void focusWrong(element),
    onSubmit: ({ value }) => {
      const values = { name: value.name.trim(), username: value.username.trim() };
      taken = undefined;
      save.mutate(
        {
          // Only what changed, so the other field never uses up its once-a-week change.
          name: value.name !== saved.name ? values.name : undefined,
          username: value.username !== saved.username ? values.username : undefined,
        },
        {
          onSuccess: () => {
            saved = values;
            form.reset(values);
            toast('Account saved');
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
  const isDirty = $derived(values.current.name !== saved.name || values.current.username !== saved.username);
  const isTaken = $derived(taken !== undefined && values.current.username === taken);
</script>

<form
  bind:this={element}
  class="edit-profile"
  novalidate
  onsubmit={(e) => {
    e.preventDefault();
    void form.handleSubmit();
  }}
>
  <NameFields {form} {profile} {taken} sent={sent.current} />
  <label class="field">
    Email
    <input type="email" value={profile.email ?? auth.user?.email ?? ''} disabled {...hintProps('email-hint')} />
    <FieldHint id="email-hint" text="Verified. It cannot be changed." />
  </label>
  {#if save.isError && !isTaken}
    <Problem>
      {errorText(save.error, 'Your changes were not saved. Try again.')}
    </Problem>
  {/if}
  <button type="submit" class="button is-solid" {...offWhile(!isDirty || save.isPending || available.data === false)}>
    Save changes
  </button>
</form>
