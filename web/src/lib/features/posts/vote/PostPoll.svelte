<script lang="ts" module>
  import { getPollOptionMedia } from './threadUtils.ts';
  import Icon from '#lib/ui/icon/Icon.svelte';
  import { useVotePoll } from './useVotePoll.svelte.ts';
  import { offWhile } from '#lib/ui/form/offWhile.ts';
  import { smallPhoto } from '#lib/platform/photos/photo.ts';
  import type { PollResponse, ThreadItem } from '#lib/features/posts/post.ts';
  import { auth } from '#lib/platform/session/auth.svelte.ts';
  import { parseTime } from '#lib/platform/time/time.ts';
  import { shortCount } from '#lib/ui/text/numbers.ts';

  function timeLeft(ms: number): string {
    const minutes = Math.ceil(ms / 60_000);
    const [n, unit] =
      minutes < 60
        ? [minutes, 'minute']
        : minutes < 1440
          ? [Math.round(minutes / 60), 'hour']
          : [Math.round(minutes / 1440), 'day'];
    return `${n} ${unit}${n === 1 ? '' : 's'} left`;
  }
</script>

<script lang="ts">
  /** Results stay hidden until you vote or the poll closes. */
  let { post, poll }: { post: ThreadItem; poll: PollResponse } = $props();
  const vote = useVotePoll(() => post);
  // shortcut: the time left is counted when the post draws, not every minute. Add a shared clock if that is missed.
  const left = $derived(parseTime(poll.ends_at).getTime() - Date.now());
  const closed = $derived(poll.expired || left <= 0);
  const mine = $derived(post.author.id === auth.user?.id);
  const chosen = $derived(poll.user_voted_option_id ?? undefined);
  const showResults = $derived(closed || mine || chosen !== undefined);
  const photos = $derived(getPollOptionMedia(post));
</script>

  <div class="poll">
    {#if poll.question}
      <p style:font-weight="600">{poll.question}</p>
    {/if}
    {#each poll.options as option, i (option.option_id)}
      {const isChosen = $derived(option.option_id === chosen)}
      {const percent = $derived(Math.round(option.percent))}
      <button
        type="button"
        class={['poll-option', showResults && 'has-result', isChosen && 'is-chosen']}
        aria-pressed={chosen === undefined ? undefined : isChosen}
        {...offWhile(closed || mine || isChosen)}
        onclick={() => vote.mutate(option.option_id)}
      >
        {#if showResults}
          <span class="poll-bar" style:width={`${percent}%`}></span>
        {/if}
        {#if photos[i]}
          <img src={smallPhoto(photos[i].url, 44)} alt="" width={44} height={44} loading="lazy" />
        {/if}
        <span style:min-width="0" style:overflow-wrap="anywhere">{option.label}</span>
        {#if isChosen}
          <Icon name="Check" size={16} aria-label="Your vote" />
        {/if}
        {#if showResults}
          <span style:margin-left="auto">{percent}%</span>
        {/if}
      </button>
    {/each}
    <p class="poll-note">
      {shortCount(poll.total_votes)} {poll.total_votes === 1 ? 'vote' : 'votes'}, {closed ? 'closed' : timeLeft(left)}
    </p>
  </div>
