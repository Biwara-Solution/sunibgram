<script lang="ts">
  import type { AnyFieldApi } from '@tanstack/svelte-form';
  import PhotoField from '#lib/features/people/edit-profile/PhotoField.svelte';
  import type { PickedPhoto } from '#lib/features/people/edit-profile/photoField.ts';
  import { bioRule, birthdayRule } from '#lib/features/people/edit-profile/rules.ts';
  import { useFaculties } from '#lib/features/people/faculty/useFaculties.svelte.ts';
  import { useFacultyLocations } from '#lib/features/people/faculty/useFacultyLocations.svelte.ts';
  import FieldHint from '#lib/ui/form/FieldHint.svelte';
  import FieldProblem from '#lib/ui/form/FieldProblem.svelte';
  import { hintProps, problemProps } from '#lib/ui/form/fieldProblem.ts';
  import { problemOf, textProps } from '#lib/ui/form/form.ts';
  import Problem from '#lib/ui/state/Problem.svelte';
  import { rules } from './signUp.ts';

  let {
    form,
    username,
    photo = $bindable(),
  }: {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any -- the type of a form names all its fields
    form: any;
    username: string;
    photo?: PickedPhoto;
  } = $props();

  const faculties = useFaculties();
  const campuses = useFacultyLocations();
</script>

<PhotoField
  username={username || 'u'}
  url={photo?.url}
  onPick={(value) => (photo = value)}
  onRemove={() => (photo = undefined)}
/>
{#if faculties.isError || campuses.isError}
  <Problem retry={() => {
        void faculties.refetch();
        void campuses.refetch();
      }}>
    Couldn't load the faculties and campuses.
  </Problem>
{/if}
<form.Field name="facultyId" validators={{ onChange: rules.facultyId }}>
  {#snippet children(field: AnyFieldApi)}
    {const wrong = $derived(problemOf(field))}
    <label class="field">
      Faculty
      <select {...textProps(field)} {...hintProps('faculty-hint', wrong)}>
        <option value="">Choose your faculty</option>
        {#each faculties.data ?? [] as f (f.faculty_id)}
          <option value={String(f.faculty_id)}>{f.faculty_name}</option>
        {/each}
      </select>
      <FieldHint id="faculty-hint" text="Cannot be changed later" error={wrong} />
    </label>
  {/snippet}
</form.Field>
<form.Field name="facultyLocationId" validators={{ onChange: rules.facultyLocationId }}>
  {#snippet children(field: AnyFieldApi)}
    {const wrong = $derived(problemOf(field))}
    <label class="field">
      Campus
      <select {...textProps(field)} {...hintProps('campus-hint', wrong)}>
        <option value="">Choose your campus</option>
        {#each campuses.data ?? [] as campus (campus.id)}
          <option value={String(campus.id)}>{campus.name}</option>
        {/each}
      </select>
      <FieldHint id="campus-hint" text="Change it every 6 months at most" error={wrong} />
    </label>
  {/snippet}
</form.Field>
<div class="field-pair">
  <form.Field name="gender">
    {#snippet children(field: AnyFieldApi)}
      <label class="field">
        Gender
        <select {...textProps(field)}>
          <option value="prefer_not_to_say">Prefer not to say</option>
          <option value="female">Female</option>
          <option value="male">Male</option>
          <option value="other">Other</option>
        </select>
      </label>
    {/snippet}
  </form.Field>
  <form.Field name="birthdayDate" validators={{ onChange: birthdayRule }}>
    {#snippet children(field: AnyFieldApi)}
      {const wrong = $derived(problemOf(field))}
      <label class="field">
        Birthday
        <input type="date" autocomplete="bday" {...textProps(field)} {...hintProps('birthday-hint', wrong)} />
        <FieldHint id="birthday-hint" text="Only you see it" error={wrong} />
      </label>
    {/snippet}
  </form.Field>
</div>
<form.Field name="bio" validators={{ onChange: bioRule }}>
  {#snippet children(field: AnyFieldApi)}
    {const wrong = $derived(problemOf(field))}
    <label class="field">
      Bio
      <textarea
        rows={3}
        placeholder="What should classmates know?"
        {...textProps(field)}
        {...problemProps('bio-problem', wrong)}></textarea>
      <FieldProblem id="bio-problem" text={wrong} />
    </label>
  {/snippet}
</form.Field>
