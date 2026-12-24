'use client';

import { useId } from 'react';
import { toast } from 'sonner';
import { Check, ChevronDown, ImagePlus, Plus, X } from '@/components/ui/icons';
import { Menu, MenuItem } from '@/components/ui/Menu';
import { compressImage, UNREADABLE } from '@/lib/compressImage';
import { newChoice, pollProblem, type PollChoice, type PollDraft } from './parts';

const MAX_CHOICES = 4;
const MAX_LABEL = 25;
const LENGTHS = [
  { hours: 1, label: '1 hour' },
  { hours: 6, label: '6 hours' },
  { hours: 24, label: '1 day' },
  { hours: 72, label: '3 days' },
  { hours: 168, label: '7 days' },
];

interface PollFieldsProps {
  poll: PollDraft;
  onChange: (change: (poll: PollDraft) => PollDraft) => void;
  onRemove: () => void;
}

export function PollFields({ poll, onChange, onRemove }: PollFieldsProps) {
  const id = useId();
  const changeChoice = (choiceId: string, change: Partial<PollChoice>) =>
    onChange((p) => ({ ...p, choices: p.choices.map((c) => (c.id === choiceId ? { ...c, ...change } : c)) }));

  const setImage = async (choice: PollChoice, file?: File) => {
    if (choice.imageUrl) URL.revokeObjectURL(choice.imageUrl);
    if (!file) return changeChoice(choice.id, { image: undefined, imageUrl: undefined });
    const image = await compressImage(file).catch(() => undefined);
    if (!image) {
      changeChoice(choice.id, { image: undefined, imageUrl: undefined });
      toast.error(UNREADABLE);
      return;
    }
    changeChoice(choice.id, { image, imageUrl: URL.createObjectURL(image) });
  };

  const someText = poll.choices.some((c) => c.label.trim());
  const problem = someText ? pollProblem(poll) : undefined;

  return (
    <fieldset className="poll-fields">
      <legend className="sr-only">Poll</legend>
      {poll.choices.map((choice, i) => (
        <div key={choice.id} className="field">
          <label htmlFor={`${id}-${choice.id}`}>Choice {i + 1}</label>
          <div className="poll-choice">
            <input
              id={`${id}-${choice.id}`}
              value={choice.label}
              maxLength={MAX_LABEL}
              autoComplete="off"
              onChange={(e) => changeChoice(choice.id, { label: e.target.value })}
            />
            {choice.imageUrl ? (
              <button
                type="button"
                className="poll-choice-photo"
                aria-label={`Remove the photo of choice ${i + 1}`}
                onClick={() => void setImage(choice)}
              >
                {/* eslint-disable-next-line @next/next/no-img-element */}
                <img src={choice.imageUrl} alt="" width={46} height={46} />
                <X size={18} />
              </button>
            ) : (
              <label className="icon-button" title="Add a photo">
                <ImagePlus size={20} />
                <input
                  type="file"
                  className="sr-only"
                  accept="image/jpeg,image/png,image/webp"
                  aria-label={`Add a photo to choice ${i + 1}`}
                  onChange={(e) => {
                    void setImage(choice, e.target.files?.[0]);
                    e.target.value = '';
                  }}
                />
              </label>
            )}
            {poll.choices.length > 2 && (
              <button
                type="button"
                className="icon-button"
                aria-label={`Remove choice ${i + 1}`}
                onClick={() => {
                  if (choice.imageUrl) URL.revokeObjectURL(choice.imageUrl);
                  onChange((p) => ({ ...p, choices: p.choices.filter((c) => c.id !== choice.id) }));
                }}
              >
                <X size={20} />
              </button>
            )}
          </div>
        </div>
      ))}
      {problem && <p className="error-text">{problem}</p>}
      <div className="poll-foot">
        {poll.choices.length < MAX_CHOICES && (
          <button
            type="button"
            className="button is-plain"
            onClick={() => onChange((p) => ({ ...p, choices: [...p.choices, newChoice()] }))}
          >
            <Plus size={18} /> Add a choice
          </button>
        )}
        <Menu
          label="Poll length"
          align="start"
          width={180}
          trigger={(props) => (
            <button {...props} className="button is-small">
              Closes after {LENGTHS.find((l) => l.hours === poll.hours)?.label}
              <ChevronDown size={16} />
            </button>
          )}
        >
          {LENGTHS.map(({ hours, label }) => (
            <MenuItem
              key={hours}
              checked={poll.hours === hours}
              icon={poll.hours === hours && <Check size={18} />}
              onSelect={() => onChange((p) => ({ ...p, hours }))}
            >
              {label}
            </MenuItem>
          ))}
        </Menu>
        <button type="button" className="button is-plain" onClick={onRemove}>
          Remove
        </button>
      </div>
    </fieldset>
  );
}
