'use client';

import { getEventPosts, type EventPostMode } from '@/lib/services/events';
import { usePostList } from './usePostList';

export function useEventPosts(eventId: string, mode: EventPostMode, enabled = true) {
  return usePostList(
    ['event', eventId, mode],
    (params, token) => getEventPosts(eventId, mode, params, token),
    { enabled: enabled && eventId.length > 0 }
  );
}
