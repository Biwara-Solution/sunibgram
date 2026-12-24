'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { useEffect, useRef, useState } from 'react';
import { useFieldArray, useForm } from 'react-hook-form';
import { z } from 'zod';
import { ImageCropModal } from '@/components/profile/ImageCropModal';
import { ImageIcon, X } from '@/components/ui/icons';
import { Ask, Modal } from '@/components/ui/Modal';
import { useCategories } from '@/hooks/useCommunities';
import { useSaveCommunity } from '@/hooks/useCommunityMutations';
import { ApiError } from '@/lib/api';
import { IMAGE_MAX_BYTES } from '@/lib/compressImage';
import { errorText } from '@/lib/errorText';
import type { Community } from '@/lib/services/communities';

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
  const file = useRef<HTMLInputElement>(null);
  const [banner, setBanner] = useState<{ file: File; url: string } | 'removed'>();
  const [crop, setCrop] = useState<{ src: string; name: string }>();
  const [leaving, setLeaving] = useState(false);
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

  const url = banner === 'removed' ? undefined : banner?.url ?? community?.banner_url;
  const changed = isDirty || !!banner;
  const takenName = save.error instanceof ApiError && save.error.message === 'community name already taken';

  useEffect(() => {
    if (banner && banner !== 'removed') return () => URL.revokeObjectURL(banner.url);
  }, [banner]);
  useEffect(() => {
    if (crop) return () => URL.revokeObjectURL(crop.src);
  }, [crop]);

  const submit = ({ rules: list, ...values }: Values) => {
    const texts = list.map(({ text }) => text).filter(Boolean);
    // The server puts new rules after the ones that stay, so everything from the first change on is new.
    const same = oldRules.findIndex((rule, i) => rule.text !== texts[i]);
    const kept = same === -1 ? oldRules.length : same;
    save.mutate(
      {
        ...values,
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

  const problem = (id: string, text?: string) =>
    text && (
      <small id={id} role="alert" className="error-text">
        {text}
      </small>
    );
  const field = (id: string, error?: unknown) => ({
    'aria-invalid': error ? true : undefined,
    'aria-describedby': error ? id : undefined,
  });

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
            disabled={!changed || save.isPending}
          >
            {community ? 'Save changes' : 'Create community'}
          </button>
        </>
      }
    >
      <form id="community-form" className="edit-profile" noValidate onSubmit={handleSubmit(submit)}>
        <div className="banner-field">
          {/* eslint-disable-next-line @next/next/no-img-element */}
          {url && <img src={url} alt="Banner" width={440} height={104} />}
          <div>
            <button type="button" className={url ? 'button is-small' : 'button is-plain'} onClick={() => file.current?.click()}>
              <ImageIcon size={20} />
              {url ? 'Change banner' : 'Choose a banner'}
            </button>
            {url && (
              <button type="button" className="button is-small" onClick={() => setBanner(community?.banner_url ? 'removed' : undefined)}>
                Remove
              </button>
            )}
          </div>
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
          Name
          <input
            {...register('name')}
            {...field('community-name', errors.name)}
            placeholder="For example, Badminton Kemanggisan"
            autoComplete="off"
          />
          {problem('community-name', errors.name?.message)}
        </label>

        <label className="field">
          Category
          {/* The key fills in the saved choice when the list arrives. */}
          <select key={categories.length} {...register('categoryId')} {...field('community-category', errors.categoryId)}>
            <option value="">Choose one</option>
            {categories.map(({ id, name }) => (
              <option key={id} value={id}>
                {name}
              </option>
            ))}
          </select>
          {problem('community-category', errors.categoryId?.message)}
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
            {...field('community-text', errors.description)}
            rows={3}
            placeholder="One or two sentences"
          />
          {problem('community-text', errors.description?.message)}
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
                  {...field(`community-rule-${i}`, error)}
                  placeholder={community ? undefined : 'Optional. You can add more later'}
                  autoComplete="off"
                />
                {problem(`community-rule-${i}`, error?.message)}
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
      {crop && (
        <ImageCropModal
          imageSrc={crop.src}
          filename={crop.name}
          aspect={3}
          maxSizeBytes={IMAGE_MAX_BYTES.banner}
          onComplete={(cropped, preview) => {
            setBanner({ file: cropped, url: preview });
            setCrop(undefined);
          }}
          onClose={() => setCrop(undefined)}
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
