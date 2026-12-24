<script lang="ts">
  import type { AnyFieldApi } from '@tanstack/svelte-form';
  import { problemOf, textProps } from '#lib/components/auth/form.ts';
  import FieldHint from '#lib/components/shared/FieldHint.svelte';
  import { hintProps } from '#lib/components/shared/fieldProblem.ts';
  import type { UserProfile } from '#lib/services/profile.ts';
  import { lockedUntil, useUsernameFree } from './nameFields.svelte.ts';
  import { nameRule, usernameRule } from './rules.ts';

  /** Display name and username, in a form that has `name` and `username`. */
  let {
    form,
    profile,
    taken,
    sent = false,
  }: {
    // eslint-disable-next-line @typescript-eslint/no-explicit-any -- the type of a form names all its fields
    form: any;
    profile: UserProfile;
    /** The username that the server refused. */
    taken?: string;
    sent?: boolean;
  } = $props();

  // The form stays the same for as long as the fields show.
  // svelte-ignore state_referenced_locally
  const typed = (form as { useSelector: <T>(read: (state: { values: { username: string } }) => T) => { current: T } })
    .useSelector((state) => state.values.username);
  const available = useUsernameFree(
    () => typed.current,
    () => profile.username,
  );
  const free = $derived(available.data);
  const nameLock = $derived(lockedUntil(profile.name_change_available_at));
  const usernameLock = $derived(lockedUntil(profile.username_change_available_at));
</script>

<form.Field name="name" validators={{ onChange: nameRule }}>
  {#snippet children(field: AnyFieldApi)}
    {const wrong = $derived(problemOf(field, sent))}
    <label class="field">
      Display name
      <input {...textProps(field)} {...hintProps('name-hint', wrong)} autocomplete="name" readonly={!!nameLock} />
      <FieldHint
        id="name-hint"
        text={nameLock ? `You can change this again on ${nameLock}.` : 'You can change this once a week.'}
        error={wrong}
      />
    </label>
  {/snippet}
</form.Field>
<!-- Some older usernames have a dot in them. Those may stay. -->
<form.Field
  name="username"
  validators={{
    onChange: ({ value }: { value: string }) =>
      value === profile.username ? undefined : usernameRule.safeParse(value).error?.issues[0].message,
  }}
>
  {#snippet children(field: AnyFieldApi)}
    {const wrong = $derived(field.state.value === taken || free === false ? 'Someone already has this username.' : undefined)}
    {const problem = $derived(problemOf(field, sent) ?? wrong)}
    <label class="field">
      Username
      <input
        {...textProps(field)}
        {...hintProps('username-hint', problem)}
        autocomplete="off"
        autocapitalize="none"
        spellcheck={false}
        readonly={!!usernameLock}
      />
      <FieldHint
        id="username-hint"
        text={usernameLock
          ? `You can change this again on ${usernameLock}.`
          : free
            ? 'Username available.'
            : 'Letters, numbers and underscores. Once a week.'}
        error={problem}
      />
    </label>
  {/snippet}
</form.Field>
