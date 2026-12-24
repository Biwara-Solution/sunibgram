'use client';

import { Check } from '@/components/ui/icons';
import { getPollOptionMedia } from '@/components/thread/threadUtils';
import { useVotePoll } from '@/hooks/useVotePoll';
import { smallPhoto } from '@/lib/photo';
import type { ThreadItem } from '@/lib/services/threads';
import { parseTime, shortCount } from '@/lib/utils';
import { useAuthStore } from '@/stores/authStore';
import { offWhile } from '@/lib/offWhile';

function timeLeft(ms: number): string {
  const minutes = Math.ceil(ms / 60_000);
  const [n, unit] =
    minutes < 60 ? [minutes, 'minute'] : minutes < 1440 ? [Math.round(minutes / 60), 'hour'] : [Math.round(minutes / 1440), 'day'];
  return `${n} ${unit}${n === 1 ? '' : 's'} left`;
}

/** Results stay hidden until you vote or the poll closes. */
export function PostPoll({ post }: { post: ThreadItem }) {
  const vote = useVotePoll(post);
  const myId = useAuthStore((s) => s.user?.id);
  const poll = post.poll;
  if (!poll) return null;

  // shortcut: the time left is counted when the post draws, not every minute. Add a shared clock if that is missed.
  // eslint-disable-next-line react-hooks/purity
  const left = parseTime(poll.ends_at).getTime() - Date.now();
  const closed = poll.expired || left <= 0;
  const mine = post.author.id === myId;
  const chosen = poll.user_voted_option_id ?? undefined;
  const showResults = closed || mine || chosen !== undefined;
  const photos = getPollOptionMedia(post);

  return (
    <div className="poll">
      {poll.question && <p style={{ fontWeight: 600 }}>{poll.question}</p>}
      {poll.options.map((option, i) => {
        const isChosen = option.option_id === chosen;
        const percent = Math.round(option.percent);
        return (
          <button
            key={option.option_id}
            type="button"
            className={`poll-option${showResults ? ' has-result' : ''}${isChosen ? ' is-chosen' : ''}`}
            aria-pressed={chosen === undefined ? undefined : isChosen}
            {...offWhile(closed || mine || isChosen)}
            onClick={() => vote.mutate(option.option_id)}
          >
            {showResults && <span className="poll-bar" style={{ width: `${percent}%` }} />}
            {photos[i] && (
              // eslint-disable-next-line @next/next/no-img-element
              <img src={smallPhoto(photos[i].url, 44)} alt="" width={44} height={44} loading="lazy" />
            )}
            <span style={{ minWidth: 0, overflowWrap: 'anywhere' }}>{option.label}</span>
            {isChosen && <Check size={16} aria-label="Your vote" />}
            {showResults && <span style={{ marginLeft: 'auto' }}>{percent}%</span>}
          </button>
        );
      })}
      <p className="poll-note">
        {shortCount(poll.total_votes)} {poll.total_votes === 1 ? 'vote' : 'votes'}, {closed ? 'closed' : timeLeft(left)}
      </p>
    </div>
  );
}
