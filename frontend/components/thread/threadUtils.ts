import type { ThreadItem, ThreadMediaResponse } from '@/lib/services/threads';

export function getPollOptionMedia(thread: Pick<ThreadItem, 'poll' | 'media'>): Array<ThreadMediaResponse | null> {
  if (!thread.poll) {
    return [];
  }

  const fallbackMedia =
    thread.media.length === thread.poll.options.length
      ? thread.media.map((item) => {
          const url = item.url.trim();
          return url ? { ...item, url } : null;
        })
      : [];

  return thread.poll.options.map((option, index) => {
    const optionUrl = option.image_url?.trim();

    if (optionUrl) {
      return { media_id: option.option_id, url: optionUrl };
    }

    return fallbackMedia[index] ?? null;
  });
}

export function getPollMedia(thread: Pick<ThreadItem, 'poll' | 'media'>): ThreadMediaResponse[] {
  return getPollOptionMedia(thread).filter((item): item is ThreadMediaResponse => item !== null);
}

export function truncateContent(value: string, maxLength = 140): string {
  return value.length > maxLength ? `${value.slice(0, maxLength - 1)}...` : value;
}
