<script lang="ts">
  import { untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import { toast } from 'svelte-sonner';
  import PostHead from '#lib/components/post/PostHead.svelte';
  import PostMedia from '#lib/components/post/PostMedia.svelte';
  import PostPhoto from '#lib/components/post/PostPhoto.svelte';
  import PostText from '#lib/components/post/PostText.svelte';
  import QuotedPost from '#lib/components/post/QuotedPost.svelte';
  import Avatar from '#lib/components/shared/Avatar.svelte';
  import FacultyTag from '#lib/components/shared/FacultyTag.svelte';
  import Ask from '#lib/components/ui/Ask.svelte';
  import Icon from '#lib/components/ui/Icon.svelte';
  import Menu from '#lib/components/ui/Menu.svelte';
  import MenuItem from '#lib/components/ui/MenuItem.svelte';
  import Modal from '#lib/components/ui/Modal.svelte';
  import Switch from '#lib/components/ui/Switch.svelte';
  import { deleteDraft, saveDraft, type Draft } from '#lib/drafts.ts';
  import { errorText } from '#lib/errorText.ts';
  import { useJoinedCommunities } from '#lib/hooks/useCommunities.svelte.ts';
  import { useCreatePost } from '#lib/hooks/useCreatePost.svelte.ts';
  import { useJoinedEvents } from '#lib/hooks/useEvents.svelte.ts';
  import { useMyProfile } from '#lib/hooks/useMyProfile.svelte.ts';
  import { offWhile } from '#lib/offWhile.ts';
  import { REPLY_CHOICES } from '#lib/services/threads.ts';
  import { auth } from '#lib/stores/auth.svelte.ts';
  import { type ComposeTarget, compose } from '#lib/stores/compose.svelte.ts';
  import { postIdOf } from '#lib/threadCache.ts';
  import { shortTimeAgo } from '#lib/utils.ts';
  import Drafts from './Drafts.svelte';
  import PartFields from './PartFields.svelte';
  import { canSend, forgetPreviews, hasContent, newChoice, newPart, type ChangePart, type Part } from './parts.ts';

  const MAX_PARTS = 10;

  const DAY_EXPLAINED = 'day-post-explained';

  let { target }: { target: ComposeTarget } = $props();
  const { replyTo } = $derived(target);
  const myProfileResult = useMyProfile();
  const { data: me } = $derived(myProfileResult);
  const joinedCommunitiesResult = useJoinedCommunities();
  const { data: communities } = $derived(joinedCommunitiesResult);
  const joinedEventsResult = useJoinedEvents();
  const { data: events = [] } = $derived(joinedEventsResult);
  const create = useCreatePost();
  // What the window starts with. After that the writer changes it. Lists are replaced, never changed in place.
  const start = untrack(() => target);
  let parts = $state.raw<Part[]>([start.again?.part ?? newPart()]);
  let mentions = $state.raw(start.again?.mentions ?? new Map<string, number>());
  let community = $state.raw(start.community);
  let event = $state.raw(start.event);
  let quote = $state.raw(start.quote);
  let replies = $state(REPLY_CHOICES[0].value);
  let day = $state(!!start.again);
  let parentId = $state<number>();
  let draftId = $state<string>();
  let opened = $state<'drafts' | 'leave' | 'day'>();
  let draftError = $state('');
  /** A community that was picked while a poll is written. */
  let pollWouldGo = $state.raw<NonNullable<ComposeTarget['community']>>();
  let body: HTMLDivElement;
  const username = $derived(auth.user?.username ?? '');
  const isWritten = $derived(parts.some(hasContent));
  const isRest = $derived(parentId !== undefined);
  const dayProblem = $derived(
    !day
      ? ''
      : parts[0].poll
        ? 'Remove the poll to use 24 hours.'
        : community
          ? 'Posts in a community stay. Choose Everyone to use 24 hours.'
          : parts.length > 1
            ? 'Only one post at a time. Remove the others to use 24 hours.'
            : '',
  );
  const ready = $derived(parts.every(canSend) && !dayProblem && !create.isPending);
  const title = $derived(replyTo ? 'Reply' : quote ? 'Quote' : parts.length > 1 ? 'New thread' : 'New post');
  const change =
    (id: string): ChangePart =>
    (edit) =>
      (parts = parts.map((p) => (p.id === id ? edit(p) : p)));
  const leave = () => {
    parts.forEach(forgetPreviews);
    compose.close();
  };
  const askToLeave = () => {
    // What is on its way cannot be taken back.
    if (create.isPending) return;
    if (isWritten) opened = 'leave';
    else leave();
  };
  const send = () => {
    if (!ready || !auth.user) return;
    create.mutate(
      {
        parts,
        mentions,
        replyTo,
        quote,
        community,
        event,
        parentId,
        replyPermission: replies,
        day,
        onSent: (part, id) => {
          forgetPreviews(part);
          parentId = id;
          parts = parts.filter((p) => p.id !== part.id);
        },
      },
      {
        onSuccess: (id) => {
          if (draftId) deleteDraft(auth.user!.id, draftId);
          compose.close();
          toast('Posted', { action: { label: 'View', onClick: () => goto(`/thread/${id}`) } });
        },
      },
    );
  };
  const keep = () => {
    try {
      saveDraft(auth.user!.id, {
        id: draftId ?? `${Date.now()}`,
        savedAt: Date.now(),
        parts: parts.map(({ text, poll }) => ({
          text,
          poll: poll && { labels: poll.choices.map((c) => c.label), hours: poll.hours },
        })),
        mentions: [...mentions],
        community,
        event,
        quote,
        replyPermission: replies,
        day,
      });
      leave();
      toast('Saved to drafts');
    } catch {
      draftError = "Couldn't save the draft. This browser has no space left for it.";
    }
  };
  const restore = (draft: Draft) => {
    parts = draft.parts.map(({ text, poll }) => ({
      ...newPart(text),
      poll: poll && { choices: poll.labels.map(newChoice), hours: poll.hours },
    }));
    mentions = new Map(draft.mentions);
    community = draft.community;
    event = draft.event;
    quote = draft.quote;
    replies = draft.replyPermission;
    day = !!draft.day;
    draftId = draft.id;
    opened = undefined;
  };
  const postTo = (chosen: NonNullable<ComposeTarget['community']>) => {
    community = chosen;
    // Polls are only for posts to everyone.
    parts = parts.map((p) => ({ ...p, poll: undefined }));
  };
  const addPart = () => {
    parts = [...parts, newPart()];
    requestAnimationFrame(() => body.querySelector<HTMLElement>('.compose-part:last-of-type textarea')?.focus());
  };
</script>

{#snippet whereTo()}{#if !replyTo && !isRest}
    <Icon name="ChevronRight" size={13} aria-label="to" />
    <Menu label="Post to" align="start" width={280}>
      {#snippet trigger(props)}
        <button {...props} class="compose-where">
          <span class="truncate">{community?.name ?? 'Everyone'}</span>
          <Icon name="ChevronDown" size={15} />
        </button>
      {/snippet}
      <MenuItem
        checked={!community}
        icon={community ? undefined : 'Check'}
        iconSize={18}
        onSelect={() => (community = undefined)}
      >
        <span class="menu-lines">
          Everyone <small>Any student can see it</small>
        </span>
      </MenuItem>
      {#each communities ?? [] as { community_id: id, community_name: name } (id)}
        <MenuItem
          checked={community?.id === id}
          icon={community?.id === id ? 'Check' : undefined}
          iconSize={18}
          onSelect={() => {
            const written = parts.some((p) => p.poll?.choices.some((c) => c.label.trim() || c.image));
            if (written) pollWouldGo = { id, name };
            else postTo({ id, name });
          }}
        >
          <span class="menu-lines">
            <span class="truncate">{name}</span> <small>Members of the community</small>
          </span>
        </MenuItem>
      {/each}
    </Menu>
  {/if}{/snippet}

{#snippet linkEvent()}{#if !replyTo && !isRest && !event && events.length > 0}
    <Menu label="Link an event" align="start" width={280}>
      {#snippet trigger(props)}
        <button {...props} class="icon-button" aria-label="Link an event" title="Link an event">
          <Icon name="Calendar" size={21} />
        </button>
      {/snippet}
      {#each events as e (e.id)}
        <MenuItem onSelect={() => (event = { id: e.id, name: e.title })}>
          <span class="truncate">{e.title}</span>
        </MenuItem>
      {/each}
    </Menu>
  {/if}{/snippet}

{#snippet forADay()}{#if !replyTo && !isRest && !day}
    <button
      type="button"
      class="icon-button"
      aria-label="Gone after 24 hours"
      title="Gone after 24 hours"
      onclick={() => (localStorage.getItem(DAY_EXPLAINED) ? (day = true) : (opened = 'day'))}
    >
      <Icon name="Clock" size={21} />
    </button>
  {/if}{/snippet}

{#snippet footer()}
  {#if create.isError}
    <p role="alert" class="compose-failed">
      <Icon name="AlertTriangle" size={18} />
      {isRest ? 'Only a part was sent.' : 'Not sent.'}
      {errorText(create.error, 'Try again.')}
    </p>
  {:else if replyTo || isRest}
    <!-- The choice was made with the first post. -->
  {:else if day}
    <p class="compose-note">Moves to your archive tomorrow</p>
  {:else if community}
    <p class="compose-note">Members can reply</p>
  {:else}
    <Menu label="Who can reply" align="start" width={300}>
      {#snippet trigger(props)}
        <button {...props} class="button is-plain">
          {REPLY_CHOICES.find((r) => r.value === replies)?.label}
          <Icon name="ChevronDown" size={17} />
        </button>
      {/snippet}
      {#each REPLY_CHOICES as { value, label } (value)}
        <MenuItem
          checked={replies === value}
          icon={replies === value ? 'Check' : undefined}
          iconSize={18}
          onSelect={() => (replies = value)}
        >
          {label}
        </MenuItem>
      {/each}
    </Menu>
  {/if}
  <button type="button" class="button is-solid" style:margin-left="auto" {...offWhile(!ready)} onclick={send}>
    {create.isPending ? 'Posting' : create.isError ? 'Send again' : 'Post'}
  </button>
{/snippet}

<Modal {title} closeLabel="Cancel" class="dialog is-compose" onClose={askToLeave} {footer}>
  {#snippet action()}
    {#if auth.user && !replyTo && !isWritten && !target.event && !target.quote}
      <button type="button" class="button is-plain" onclick={() => (opened = 'drafts')}> Drafts</button>
    {/if}
  {/snippet}
  <div bind:this={body} class="compose">
    {#if replyTo}
      <div class="post-row" data-line>
        <PostPhoto author={replyTo.author} />
        <div class="post-parent">
          <PostHead
            id={replyTo.id}
            author={replyTo.author}
            time={shortTimeAgo(replyTo.time_ago)}
            exactTime={replyTo.created_at}
          />
          <PostText text={replyTo.content} />
          <PostMedia media={replyTo.media} author={replyTo.author.username} />
        </div>
      </div>
    {/if}
    {#each parts as part, i (part.id)}
      <div class="post-row compose-part" data-line={(!replyTo && !quote) || i < parts.length - 1 || undefined}>
        <span class="post-photo">
          <Avatar {username} avatarUrl={me?.avatar} size={36} />
        </span>
        <div>
          <div class="post-head">
            <span class="post-name">{username}</span>
            <FacultyTag name={me?.faculty?.faculty_name} />
            {#if i === 0}
              {@render whereTo()}
            {/if}
            {#if parts.length > 1}
              <button
                type="button"
                class="icon-button post-menu"
                aria-label={`Remove post ${i + 1}`}
                onclick={() => {
                  forgetPreviews(part);
                  parts = parts.filter((p) => p.id !== part.id);
                }}
              >
                <Icon name="X" size={18} />
              </button>
            {/if}
          </div>
          <PartFields
            {part}
            onChange={change(part.id)}
            {mentions}
            label={replyTo ? 'Your reply' : parts.length > 1 ? `Post ${i + 1}` : 'Your post'}
            placeholder={replyTo
              ? `Reply to ${replyTo.author.username}`
              : quote
                ? 'Add your own words'
                : i === 0
                  ? 'What is happening on campus?'
                  : 'Say more'}
            autoFocus={i === 0}
            allowPoll={i === 0 && !replyTo && !quote && !community && !isRest && !day}
          >
            {#snippet tools()}
              {#if i === 0}
                {@render linkEvent()}
                {@render forADay()}
              {/if}
            {/snippet}
          </PartFields>
          {#if quote}
            <QuotedPost id={postIdOf(quote)} post={quote} still />
          {/if}
          {#if i === 0 && event && !isRest}
            <p class="post-event">
              <Icon name="Calendar" size={20} />
              <span class="truncate">{event.name}</span>
              {#if !target.event}
                <button
                  type="button"
                  class="icon-button"
                  aria-label="Remove the event"
                  onclick={() => (event = undefined)}
                >
                  <Icon name="X" size={18} />
                </button>
              {/if}
            </p>
          {/if}
        </div>
      </div>
    {/each}
    {#if !replyTo && !quote && !day && parts.length < MAX_PARTS}
      <button type="button" class="compose-more" disabled={!parts.every(hasContent)} onclick={addPart}>
        <Avatar {username} avatarUrl={me?.avatar} size={20} />Add another post to this thread
      </button>
    {/if}
    {#if day}
      <div class="compose-day">
        <Icon name="Clock" size={20} />
        <div>
          <b>Gone after 24 hours</b>
          <p role="status" class={dayProblem ? 'error-text' : undefined}>
            {dayProblem || 'Replies come to you as messages'}
          </p>
        </div>
        <Switch label="Gone after 24 hours" checked onChange={(value) => (day = value)} />
      </div>
    {/if}
  </div>
</Modal>
{#if opened === 'drafts' && auth.user}
  <Drafts userId={auth.user.id} onPick={restore} onClose={() => (opened = undefined)} />
{/if}
{#if opened === 'day'}
  <Ask
    title="Gone after 24 hours"
    text="It moves to your archive. Someone can still take a screenshot."
    ok="Got it"
    no="Do not use"
    onOk={() => {
      localStorage.setItem(DAY_EXPLAINED, 'yes');
      day = true;
      opened = undefined;
    }}
    onClose={() => (opened = undefined)}
  />
{/if}
{#if pollWouldGo}
  <Ask
    danger
    title="Remove the poll?"
    text="Polls are only for posts to everyone."
    ok="Remove the poll"
    onOk={() => {
      postTo(pollWouldGo!);
      pollWouldGo = undefined;
    }}
    onClose={() => (pollWouldGo = undefined)}
  />
{/if}
{#if opened === 'leave'}
  {#if replyTo || isRest}
    <Ask
      danger
      title={replyTo ? 'Discard this reply?' : 'Discard the rest?'}
      text={isRest ? 'The posts that were sent stay.' : undefined}
      ok="Discard"
      onOk={leave}
      onClose={() => (opened = undefined)}
    />
  {:else}
    <Ask
      title="Save to drafts?"
      text={parts.some((p) => p.files.length > 0 || p.preparing || p.poll?.choices.some((c) => c.image))
        ? 'You can finish this post later. The photos are not saved.'
        : 'You can finish this post later.'}
      ok="Save"
      other={{ label: "Don't save", onClick: leave }}
      error={draftError}
      onOk={keep}
      onClose={() => (opened = undefined)}
    />
  {/if}
{/if}
