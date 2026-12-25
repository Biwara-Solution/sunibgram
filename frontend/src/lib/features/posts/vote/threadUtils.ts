import type { ThreadItem, ThreadMediaResponse } from '#lib/features/posts/post.ts';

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
