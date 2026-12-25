<script lang="ts">
  import { goto } from '$app/navigation';
  import { untrack } from 'svelte';
  import { ApiError } from '#lib/platform/api/api.ts';
  import PickPeople from '#lib/features/messages/open-chat/PickPeople.svelte';
  import type { Person } from '#lib/features/messages/open-chat/pickPeople.ts';
  import FieldHint from '#lib/ui/form/FieldHint.svelte';
  import FieldProblem from '#lib/ui/form/FieldProblem.svelte';
  import { hintProps, problemProps } from '#lib/ui/form/fieldProblem.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import Modal from '#lib/ui/dialog/Modal.svelte';
  import Problem from '#lib/ui/state/Problem.svelte';
  import Switch from '#lib/ui/form/Switch.svelte';
  import { errorText } from '#lib/platform/errors/errorText.ts';
  import { cleanTopic } from '#lib/features/feeds/feedText.ts';
  import { useSaveFeed } from './useSaveFeed.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { MAX_FEED_NAME, MAX_TOPIC, MAX_TOPICS, MIN_TOPIC, type OpenFeed } from '#lib/features/feeds/feed.ts';

  interface FeedFormProps {
    /** Without it, the window makes a new feed. */
    feed?: OpenFeed;
    /** A new feed starts with this topic. */
    topic?: string;
    onDelete?: () => void;
    onClose: () => void;
  }
  let { feed, topic, onDelete, onClose }: FeedFormProps = $props();
  const id = $props.id();
  const save = useSaveFeed();
  let topicField = $state<HTMLInputElement>();
  // The fields start with the saved feed. A change of it while the window is open does not touch them.
  const start = untrack(() => feed);
  const firstTopic = untrack(() => topic);
  let name = $state(start?.name ?? firstTopic ?? '');
  let topics = $state(start?.topics ?? (firstTopic ? [firstTopic] : []));
  let typed = $state('');
  let topicProblem = $state<string>();
  let people = $state<Person[]>(
    (start?.people ?? []).map((p) => ({
      id: p.user_id,
      username: p.username,
      avatarUrl: p.avatar_url,
      faculty: p.faculty_name,
    })),
  );
  let isPublic = $state(start?.is_public ?? false);
  const nameTaken = $derived(save.error instanceof ApiError && save.error.code === 'feed_name_taken');
  const isReady = $derived(
    !!name.trim() && (topics.length > 0 || people.length > 0 || cleanTopic(typed).length >= MIN_TOPIC),
  );
  /** Returns every topic with the typed one, or nothing when that one does not fit. */
  const addTyped = () => {
    const word = cleanTopic(typed);
    if (word && !topics.includes(word)) {
      const problem =
        topics.length >= MAX_TOPICS
          ? 'Remove a topic to add another.'
          : word.length < MIN_TOPIC
            ? `Use at least ${MIN_TOPIC} characters.`
            : undefined;
      topicProblem = problem;
      if (problem) return topicField?.focus();
    }
    const all = !word || topics.includes(word) ? topics : [...topics, word];
    topics = all;
    typed = '';
    return all;
  };
  const submit = () => {
    const all = addTyped();
    if (!all) return;
    save.mutate(
      { id: feed?.id, name: name.trim(), topics: all, people: people.map((p) => p.id), is_public: isPublic },
      {
        onSuccess: (saved) => {
          onClose();
          if (!start) void goto(`/feeds/${saved.id}`);
        },
      },
    );
  };
</script>

<Modal title={feed ? 'Edit feed' : 'New feed'} closeLabel="Cancel" class="dialog is-high" {onClose}>
  {#snippet footer()}
    {#if onDelete}
      <button type="button" class="button is-danger" onclick={onDelete}>Delete feed</button>
    {/if}
    {#if save.isError && !nameTaken}
      <Problem>
        {errorText(save.error, "Couldn't save the feed. Try again.")}
      </Problem>
    {:else if !isReady}
      <p class="feed-form-note">Add a name and one topic or person</p>
    {/if}
    <button
      type="submit"
      form={id}
      class="button is-solid"
      style:margin-left="auto"
      {...offWhile(!isReady || save.isPending)}
    >
      {feed ? 'Save' : 'Make feed'}
    </button>
  {/snippet}
  <!-- Only the name is in the form, so Enter in the other fields does not save. -->
  <form
    {id}
    class="feed-form"
    onsubmit={(e) => {
      e.preventDefault();
      submit();
    }}
  >
    <label class="field">
      Name<input
        data-autofocus
        value={name}
        maxlength={MAX_FEED_NAME}
        autocomplete="off"
        placeholder="For example, Lab reports"
        {...problemProps(`${id}-name`, nameTaken)}
        oninput={(e) => {
          name = e.currentTarget.value;
          save.reset();
        }}
      />
      <FieldProblem id={`${id}-name`} text={nameTaken ? 'You already have a feed with this name.' : undefined} />
    </label>
  </form>
  <div class="feed-form">
    <div class="field">
      <label for={`${id}-topic`}>Topics</label>
      <input
        bind:this={topicField}
        id={`${id}-topic`}
        value={typed}
        maxlength={MAX_TOPIC}
        autocomplete="off"
        enterkeyhint="done"
        placeholder="Type a word, then Enter"
        {...hintProps(`${id}-topics`, topicProblem)}
        oninput={(e) => {
          typed = e.currentTarget.value;
          topicProblem = undefined;
        }}
        onkeydown={(e) => {
          if (e.key === 'Enter' && !e.isComposing) addTyped();
        }}
      />
      <FieldHint id={`${id}-topics`} text={`Up to ${MAX_TOPICS}`} error={topicProblem} />
    </div>
    {#if topics.length > 0}
      <ul class="topic-list" aria-label="Topics in this feed">
        {#each topics as t (t)}
          <li>
            <span class="truncate">{t}</span>
            <button
              type="button"
              aria-label={`Remove ${t}`}
              onclick={() => {
                topics = topics.filter((other) => other !== t);
                topicProblem = undefined;
                topicField?.focus();
              }}
            >
              <Icon name="X" size={15} />
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>
  <PickPeople label="People" first={5} chosen={people} onChange={(value) => (people = value)} />
  <div class="feed-form-share">
    <div>
      <b>Let others follow this feed</b>
      <p>{isPublic ? 'They see its topics, not who is in it' : 'Off means only you see it'}</p>
    </div>
    <Switch label="Let others follow this feed" checked={isPublic} onChange={(value) => (isPublic = value)} />
  </div>
</Modal>
