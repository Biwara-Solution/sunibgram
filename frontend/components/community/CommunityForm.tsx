'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { useState } from 'react';
import { useFieldArray, useForm } from 'react-hook-form';
import { z } from 'zod';
import { BannerField, type NewBanner } from '@/components/shared/BannerField';
import { FieldProblem, problemProps } from '@/components/shared/FieldProblem';
import { X } from '@/components/ui/icons';
import { Ask, Modal } from '@/components/ui/Modal';
import { useCategories } from '@/hooks/useCommunities';
import { useSaveCommunity } from '@/hooks/useCommunityMutations';
import { ApiError } from '@/lib/api';
import { errorText } from '@/lib/errorText';
import type { Community } from '@/lib/services/communities';
import { offWhile } from '@/lib/offWhile';

const MAX_RULES = 10;

const schema = z.object({
  name: z.string().trim().min(1, 'Add a name.').max(100, 'A name can have 100 characters at most.'),
  categoryId: z.string().min(1, 'Pick a category.'),
  description: z.string().trim().max(2000, 'This can have 2,000 characters at most.'),
  visibility: z.enum(['PUBLIC', 'PRIVATE']),
  rules: z.array(z.object({ text: z.string().trim().max(500, 'A rule can have 500 characters at most.') })),
});

type Values = z.infer<typeof schema>;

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

export function CommunityForm({ community, onSaved, onClose }: CommunityFormProps) {
  const save = useSaveCommunity(community?.community_id);
  const { data: categories = [], isError: noCategories, refetch } = useCategories();
  const [banner, setBanner] = useState<NewBanner>();
  const [leaving, setLeaving] = useState(false);
  /** The values that wait for a yes before a private community becomes public. */
  const [opening, setOpening] = useState<Values>();
  const oldRules = community?.rules ?? [];

  const {
    register,
    handleSubmit,
    control,
    setError,
    formState: { errors, isDirty },
  } = useForm<Values>({
    resolver: zodResolver(schema),
    mode: 'onTouched',
    defaultValues: {
      name: community?.name ?? '',
      categoryId: community?.category_id ?? '',
      description: community?.description ?? '',
      visibility: community?.visibility ?? 'PUBLIC',
      rules: community ? oldRules.map(({ text }) => ({ text })) : [{ text: '' }],
    },
  });
  const rules = useFieldArray({ control, name: 'rules' });

  const changed = isDirty || !!banner;
  const takenName = save.error instanceof ApiError && save.error.message === 'community name already taken';

  const submit = ({ rules: list, ...values }: Values, confirmPublic?: boolean) => {
    const texts = list.map(({ text }) => text).filter(Boolean);
    // The server puts new rules after the ones that stay, so everything from the first change on is new.
    const same = oldRules.findIndex((rule, i) => rule.text !== texts[i]);
    const kept = same === -1 ? oldRules.length : same;
    save.mutate(
      {
        ...values,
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
          if (error instanceof ApiError && error.message === 'community name already taken') {
            setError('name', { message: errorText(error) }, { shouldFocus: true });
          }
        },
      },
    );
  };

  return (
    <Modal
      title={community ? 'Edit community' : 'Create a community'}
      closeLabel="Cancel"
      width={480}
      onClose={() => (changed && !save.isPending ? setLeaving(true) : onClose())}
      footer={
        <>
          {save.isError && !takenName && (
            <p role="alert" className="error-text">
              {errorText(save.error, community ? 'Your changes were not saved. Try again.' : 'The community was not created. Try again.')}
            </p>
          )}
          <button
            type="submit"
            form="community-form"
            className="button is-solid"
            style={{ marginLeft: 'auto' }}
            {...offWhile(!changed || save.isPending)}
          >
            {community ? 'Save changes' : 'Create community'}
          </button>
        </>
      }
    >
      <form
        id="community-form"
        className="edit-profile"
        noValidate
        onSubmit={handleSubmit((values) =>
          community?.visibility === 'PRIVATE' && values.visibility === 'PUBLIC' ? setOpening(values) : submit(values),
        )}
      >
        <BannerField what="banner" saved={community?.banner_url} value={banner} onChange={setBanner} />

        <label className="field">
          Name
          <input
            {...register('name')}
            {...problemProps('community-name', errors.name)}
            placeholder="For example, Badminton Kemanggisan"
            autoComplete="off"
          />
          <FieldProblem id="community-name" text={errors.name?.message} />
        </label>

        <label className="field">
          Category
          {/* The key fills in the saved choice when the list arrives. */}
          <select key={categories.length} {...register('categoryId')} {...problemProps('community-category', errors.categoryId)}>
            <option value="">Choose one</option>
            {categories.map(({ id, name }) => (
              <option key={id} value={id}>
                {name}
              </option>
            ))}
          </select>
          <FieldProblem id="community-category" text={errors.categoryId?.message} />
        </label>
        {noCategories && categories.length === 0 && (
          <p className="error-text">
            Couldn&apos;t load the categories.{' '}
            <button type="button" className="link" onClick={() => void refetch()}>
              Try again
            </button>
          </p>
        )}

        <label className="field">
          What is it for?
          <textarea
            {...register('description')}
            {...problemProps('community-text', errors.description)}
            rows={3}
            placeholder="One or two sentences"
          />
          <FieldProblem id="community-text" text={errors.description?.message} />
        </label>

        <fieldset className="choices">
          <legend>Who can join</legend>
          {KINDS.map(({ value, label, hint }) => (
            <label key={value} className="choice">
              <input type="radio" value={value} {...register('visibility')} />
              <span>
                {label}
                <small>{hint}</small>
              </span>
            </label>
          ))}
        </fieldset>

        {rules.fields.map((rule, i) => {
          const error = errors.rules?.[i]?.text;
          const label = community ? `Rule ${i + 1}` : 'First rule';
          return (
            <div key={rule.id} className="rule-field">
              <label className="field">
                {label}
                <input
                  {...register(`rules.${i}.text`)}
                  {...problemProps(`community-rule-${i}`, error)}
                  placeholder={community ? undefined : 'Optional. You can add more later'}
                  autoComplete="off"
                />
                <FieldProblem id={`community-rule-${i}`} text={error?.message} />
              </label>
              {community && (
                <button type="button" className="icon-button" aria-label={`Remove rule ${i + 1}`} onClick={() => rules.remove(i)}>
                  <X size={20} />
                </button>
              )}
            </div>
          );
        })}
        {community && rules.fields.length < MAX_RULES && (
          <button type="button" className="button is-small" style={{ alignSelf: 'flex-start' }} onClick={() => rules.append({ text: '' })}>
            Add a rule
          </button>
        )}
      </form>
      {opening && (
        <Ask
          danger
          title="Make this community public?"
          text="Every student will be able to read all of its posts, the old ones too."
          ok="Make public"
          onOk={() => {
            setOpening(undefined);
            submit(opening, true);
          }}
          onClose={() => setOpening(undefined)}
        />
      )}
      {leaving && (
        <Ask
          danger
          title={community ? 'Discard your changes?' : 'Discard this community?'}
          text={community ? 'They are not saved yet.' : 'It is not created yet.'}
          ok="Discard"
          onOk={onClose}
          onClose={() => setLeaving(false)}
        />
      )}
    </Modal>
  );
}
