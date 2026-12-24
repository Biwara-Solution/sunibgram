<script lang="ts">
  import { toast } from 'svelte-sonner';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Menu from '#lib/components/ui/Menu.svelte';
  import MenuItem from '#lib/components/ui/MenuItem.svelte';
  import { compressImage, UNREADABLE } from '#lib/compressImage.ts';
  import { newChoice, pollProblem, type PollChoice, type PollDraft } from './parts.ts';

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
  let { poll, onChange, onRemove }: PollFieldsProps = $props();
  const id = $props.id();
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
  const someText = $derived(poll.choices.some((c) => c.label.trim()));
  const problem = $derived(someText ? pollProblem(poll) : undefined);
</script>

<fieldset class="poll-fields">
  <legend class="sr-only">Poll</legend>
  {#each poll.choices as choice, i (choice.id)}
    <div class="field">
      <label for={`${id}-${choice.id}`}>Choice {i + 1}</label>
      <div class="poll-choice">
        <input
          id={`${id}-${choice.id}`}
          value={choice.label}
          maxlength={MAX_LABEL}
          autocomplete="off"
          oninput={(e) => changeChoice(choice.id, { label: e.currentTarget.value })}
        />
        {#if choice.imageUrl}
          <button
            type="button"
            class="poll-choice-photo"
            aria-label={`Remove the photo of choice ${i + 1}`}
            onclick={() => void setImage(choice)}
          >
            <img src={choice.imageUrl} alt="" width={46} height={46} />
            <Icon name="X" size={18} />
          </button>
        {:else}
          <label class="icon-button" title="Add a photo">
            <Icon name="ImagePlus" size={20} />
            <input
              type="file"
              class="sr-only"
              accept="image/jpeg,image/png,image/webp"
              aria-label={`Add a photo to choice ${i + 1}`}
              onchange={(e) => {
                void setImage(choice, e.currentTarget.files?.[0]);
                e.currentTarget.value = '';
              }}
            />
          </label>
        {/if}
        {#if poll.choices.length > 2}
          <button
            type="button"
            class="icon-button"
            aria-label={`Remove choice ${i + 1}`}
            onclick={() => {
              if (choice.imageUrl) URL.revokeObjectURL(choice.imageUrl);
              onChange((p) => ({ ...p, choices: p.choices.filter((c) => c.id !== choice.id) }));
            }}
          >
            <Icon name="X" size={20} />
          </button>
        {/if}
      </div>
    </div>
  {/each}
  {#if problem}
    <p class="error-text">{problem}</p>
  {/if}
  <div class="poll-foot">
    {#if poll.choices.length < MAX_CHOICES}
      <button
        type="button"
        class="button is-plain"
        onclick={() => onChange((p) => ({ ...p, choices: [...p.choices, newChoice()] }))}
      >
        <Icon name="Plus" size={18} /> Add a choice
      </button>
    {/if}
    <Menu label="Poll length" align="start" width={180}>
      {#snippet trigger(props)}
        <button {...props} class="button is-small">
          Closes after {LENGTHS.find((l) => l.hours === poll.hours)?.label}
          <Icon name="ChevronDown" size={16} />
        </button>
      {/snippet}
      {#each LENGTHS as { hours, label } (hours)}
        <MenuItem
          checked={poll.hours === hours}
          icon={poll.hours === hours ? 'Check' : undefined}
          iconSize={18}
          onSelect={() => onChange((p) => ({ ...p, hours }))}
        >
          {label}
        </MenuItem>
      {/each}
    </Menu>
    <button type="button" class="button is-plain" onclick={onRemove}> Remove</button>
  </div>
</fieldset>
