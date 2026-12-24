<script lang="ts">
  import { createForm } from '@tanstack/svelte-form';
  import { untrack } from 'svelte';
  import { z } from 'zod';
  import { isCode } from '#lib/api.ts';
  import { focusWrong, problemOf, textProps } from '#lib/components/auth/form.ts';
  import BannerField from '#lib/components/shared/BannerField.svelte';
  import FieldProblem from '#lib/components/shared/FieldProblem.svelte';
  import type { NewBanner } from '#lib/components/shared/bannerField.ts';
  import { problemProps } from '#lib/components/shared/fieldProblem.ts';
  import Ask from '#lib/components/ui/Ask.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Modal from '#lib/components/ui/Modal.svelte';
  import { errorText } from '#lib/errorText.ts';
  import { useCategories } from '#lib/hooks/useCommunities.svelte.ts';
  import { useSaveCommunity } from '#lib/hooks/useCommunityMutations.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import type { Community, CommunityVisibility } from '#lib/services/communities.ts';

  const MAX_RULES = 10;

  const rules = {
    name: z.string().trim().min(1, 'Add a name.').max(50, 'A name can have 50 characters at most.'),
    categoryId: z.string().min(1, 'Pick a category.'),
    description: z.string().trim().max(2000, 'This can have 2,000 characters at most.'),
    rule: z.string().trim().max(500, 'A rule can have 500 characters at most.'),
  };

  const KINDS = [
    { value: 'PUBLIC', label: 'Public', hint: 'Anyone can join and read' },
    { value: 'PRIVATE', label: 'Private', hint: 'People ask, an admin accepts' },
  ] as const;

  interface CommunityFormProps {
    /** The community to change. Without it the window makes a new one. */
    community?: Community;
    onSaved: (id: number) => void;
    onClose: () => void;
  }
  let { community, onSaved, onClose }: CommunityFormProps = $props();
  const save = useSaveCommunity(() => community?.community_id);
  const categoryList = useCategories();
  const categories = $derived(categoryList.data ?? []);
  let banner = $state<NewBanner>();
  let leaving = $state(false);
  let element: HTMLFormElement;
  /** The name that the server refused. */
  let taken = $state<string>();
  const oldRules = $derived(community?.rules ?? []);

  // What the community was when the window opened.
  const saved = untrack(() => ({
    name: community?.name ?? '',
    categoryId: community?.category_id ?? '',
    description: community?.description ?? '',
    visibility: (community?.visibility ?? 'PUBLIC') as CommunityVisibility,
    rules: community ? oldRules.map(({ text }) => ({ text })) : [{ text: '' }],
  }));
  type Values = typeof saved;
  /** The values that wait for a yes before a private community becomes public. */
  let opening = $state.raw<Values>();

  const submit = (values: Values, confirmPublic?: boolean) => {
    const texts = values.rules.map(({ text }) => text.trim()).filter(Boolean);
    // The server puts new rules after the ones that stay, so everything from the first change on is new.
    const same = oldRules.findIndex((rule, i) => rule.text !== texts[i]);
    const kept = same === -1 ? oldRules.length : same;
    taken = undefined;
    save.mutate(
      {
        name: values.name.trim(),
        categoryId: values.categoryId,
        description: values.description.trim(),
        visibility: values.visibility,
        confirmPublic,
        keepRules: oldRules.slice(0, kept).map((rule) => rule.id),
        newRules: texts.slice(kept),
        banner: banner && banner !== 'removed' ? banner.file : undefined,
        clearBanner: banner === 'removed',
      },
      {
        onSuccess: (id) => {
          onClose();
          onSaved(id);
        },
        onError: (error) => {
          if (!isCode(error, 'community_name_taken')) return;
          taken = values.name;
          void focusWrong(element);
        },
      },
    );
  };

  const form = createForm(() => ({
    defaultValues: saved,
    canSubmitWhenInvalid: true,
    onSubmitInvalid: () => void focusWrong(element),
    onSubmit: ({ value }) => {
      if (community?.visibility === 'PRIVATE' && value.visibility === 'PUBLIC') opening = value;
      else submit(value);
    },
  }));
  const values = form.useSelector((state) => state.values);
  const sent = form.useSelector((state) => state.submissionAttempts > 0);
  const changed = $derived(JSON.stringify(values.current) !== JSON.stringify(saved) || !!banner);
  const takenName = $derived(isCode(save.error, 'community_name_taken'));
</script>

<Modal
  title={community ? 'Edit community' : 'Create a community'}
  closeLabel="Cancel"
  width={480}
  onClose={() => (changed && !save.isPending ? (leaving = true) : onClose())}
>
  {#snippet footer()}
    {#if save.isError && !takenName}
      <p role="alert" class="error-text">
        {errorText(
          save.error,
          community ? 'Your changes were not saved. Try again.' : 'The community was not created. Try again.',
        )}
      </p>
    {/if}
    <button
      type="submit"
      form="community-form"
      class="button is-solid"
      style:margin-left="auto"
      {...offWhile(!changed || save.isPending)}
    >
      {community ? 'Save changes' : 'Create community'}
    </button>
  {/snippet}
  <form
    bind:this={element}
    id="community-form"
    class="edit-profile"
    novalidate
    onsubmit={(e) => {
      e.preventDefault();
      void form.handleSubmit();
    }}
  >
    <BannerField what="banner" saved={community?.banner_url} value={banner} onChange={(value) => (banner = value)} />
    <form.Field name="name" validators={{ onChange: rules.name }}>
      {#snippet children(field)}
        {const wrong = $derived(field.state.value === taken ? errorText(save.error) : problemOf(field, sent.current))}
        <label class="field">
          Name
          <input
            {...textProps(field)}
            {...problemProps('community-name', wrong)}
            placeholder="For example, Badminton Kemanggisan"
            autocomplete="off"
          />
          <FieldProblem id="community-name" text={wrong} />
        </label>
      {/snippet}
    </form.Field>
    <form.Field name="categoryId" validators={{ onChange: rules.categoryId }}>
      {#snippet children(field)}
        {const wrong = $derived(problemOf(field, sent.current))}
        <label class="field">
          Category
          <select {...textProps(field)} {...problemProps('community-category', wrong)}>
            <option value="">Choose one</option>
            {#each categories as { id, name } (id)}
              <option value={id}>{name}</option>
            {/each}
          </select>
          <FieldProblem id="community-category" text={wrong} />
        </label>
      {/snippet}
    </form.Field>
    {#if categoryList.isError && categories.length === 0}
      <p class="error-text">
        Couldn't load the categories.
        <button type="button" class="link" onclick={() => void categoryList.refetch()}>Try again</button>
      </p>
    {/if}
    <form.Field name="description" validators={{ onChange: rules.description }}>
      {#snippet children(field)}
        {const wrong = $derived(problemOf(field, sent.current))}
        <label class="field">
          What is it for?
          <textarea
            {...textProps(field)}
            {...problemProps('community-text', wrong)}
            rows={3}
            placeholder="One or two sentences"></textarea>
          <FieldProblem id="community-text" text={wrong} />
        </label>
      {/snippet}
    </form.Field>
    <form.Field name="visibility">
      {#snippet children(field)}
        <fieldset class="choices">
          <legend>Who can join</legend>
          {#each KINDS as { value, label, hint } (value)}
            <label class="choice">
              <input
                type="radio"
                name="visibility"
                {value}
                checked={field.state.value === value}
                onchange={() => field.handleChange(value)}
              />
              <span>
                {label}
                <small>{hint}</small>
              </span>
            </label>
          {/each}
        </fieldset>
      {/snippet}
    </form.Field>
    <form.Field name="rules" mode="array">
      {#snippet children(list)}
        {#each { length: list.state.value.length }, i (i)}
          {const label = $derived(community ? `Rule ${i + 1}` : 'First rule')}
          <div class="rule-field">
            <form.Field name={`rules[${i}].text`} validators={{ onChange: rules.rule }}>
              {#snippet children(field)}
                {const wrong = $derived(problemOf(field, sent.current))}
                <label class="field">
                  {label}
                  <input
                    {...textProps(field)}
                    {...problemProps(`community-rule-${i}`, wrong)}
                    placeholder={community ? undefined : 'Optional. You can add more later'}
                    autocomplete="off"
                  />
                  <FieldProblem id={`community-rule-${i}`} text={wrong} />
                </label>
              {/snippet}
            </form.Field>
            {#if community}
              <button
                type="button"
                class="icon-button"
                aria-label={`Remove rule ${i + 1}`}
                onclick={() => list.removeValue(i)}
              >
                <Icon name="X" size={20} />
              </button>
            {/if}
          </div>
        {/each}
        {#if community && list.state.value.length < MAX_RULES}
          <button
            type="button"
            class="button is-small"
            style:align-self="flex-start"
            onclick={() => list.pushValue({ text: '' })}
          >
            Add a rule
          </button>
        {/if}
      {/snippet}
    </form.Field>
  </form>
  {#if opening}
    <Ask
      danger
      title="Make this community public?"
      text="Every student will be able to read all of its posts, the old ones too."
      ok="Make public"
      onOk={() => {
        const values = opening!;
        opening = undefined;
        submit(values, true);
      }}
      onClose={() => (opening = undefined)}
    />
  {/if}
  {#if leaving}
    <Ask
      danger
      title={community ? 'Discard your changes?' : 'Discard this community?'}
      text={community ? 'They are not saved yet.' : 'It is not created yet.'}
      ok="Discard"
      onOk={onClose}
      onClose={() => (leaving = false)}
    />
  {/if}
</Modal>
