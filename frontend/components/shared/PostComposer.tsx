'use client';

import { zodResolver } from '@hookform/resolvers/zod';
import { ImagePlus, LoaderCircle, X, Loader2, Globe, ChevronDown, Smile, Film, Users, Check, BarChart3, Plus, UserCheck, CalendarDays } from 'lucide-react';
import {
  type ChangeEvent,
  type FormEvent,
  type KeyboardEvent as ReactKeyboardEvent,
  useCallback,
  useEffect,
  useRef,
  useState,
} from 'react';
import dynamic from 'next/dynamic';
import { useMutation, useQueryClient } from '@tanstack/react-query';
import { useFieldArray, useForm, useWatch } from 'react-hook-form';
import { z } from 'zod';
import { Avatar } from './Avatar';
import { useMyProfile } from '@/hooks/useMyProfile';
import { useAuthStore } from '@/stores/authStore';
import {
  createThread,
  createEventThread,
  THREAD_CONTENT_MAX,
  type ThreadMutationParams,
  type ThreadResponse,
  type ThreadItem,
  type MentionUser,
} from '@/lib/services/threads';
import { MentionAutocomplete } from '@/components/thread/MentionAutocomplete';
import {
  createCommunityThread,
  type CommunityData,
  type CommunityMessageResponse,
} from '@/lib/services/communities';
import { Input } from '@/components/ui/input';
import { useJoinedCommunities } from '@/hooks/useCommunities';
import { useMyJoinedEventItems } from '@/hooks/useMyJoinedEventItems';
import { compressImages, IMAGE_MAX_BYTES } from '@/lib/compressImage';
import { encodeMentions } from '@/lib/mentions';
import { toast } from 'sonner';
import { GifPicker } from '@/components/chat/GifPicker';
import type { EmojiClickData } from 'emoji-picker-react';

const EmojiPicker = dynamic(() => import('emoji-picker-react'), { ssr: false });

type PreviewKind = 'image' | 'video' | 'file';

interface FilePreview {
  id: string;
  file: File;
  kind: PreviewKind;
  url: string;
}

export interface PostComposerProps {
  placeholder?: string;
  parentId?: number;
  formId?: string;
  autoFocus?: boolean;
  onSuccess?: () => void;
  preselectedEventId?: string;
  preselectedEventTitle?: string;
  preselectedIsOfficialEvent?: boolean;
}

interface MutateContext {
  previousFeed?: [readonly unknown[], unknown][];
  previousReplies?: [readonly unknown[], unknown][];
  savedContent: string;
}

const MAX_POLL_OPTIONS = 4;
const MAX_POLL_LABEL_LENGTH = 25;
const MIN_POLL_DURATION_SECONDS = 5 * 60;
const MAX_POLL_DURATION_SECONDS = 7 * 24 * 60 * 60;

const pollSchema = z.object({
  enabled: z.boolean(),
  options: z.array(
    z.object({
      label: z.string().max(MAX_POLL_LABEL_LENGTH, `Choice must be ${MAX_POLL_LABEL_LENGTH} characters or less.`),
      image: z.custom<File | undefined>((value) => value === undefined || value instanceof File),
    })
  ).min(2).max(MAX_POLL_OPTIONS),
  days: z.number().int().min(0).max(7),
  hours: z.number().int().min(0).max(23),
  minutes: z.number().int().min(0).max(59),
}).superRefine((value, ctx) => {
  if (!value.enabled) {
    return;
  }

  value.options.forEach((option, index) => {
    const label = option.label.trim();
    if (label.length === 0) {
      ctx.addIssue({
        code: z.ZodIssueCode.custom,
        message: 'Choice is required.',
        path: ['options', index, 'label'],
      });
    }
  });

  const durationSeconds =
    value.days * 24 * 60 * 60 +
    value.hours * 60 * 60 +
    value.minutes * 60;

  if (durationSeconds < MIN_POLL_DURATION_SECONDS || durationSeconds > MAX_POLL_DURATION_SECONDS) {
    ctx.addIssue({
      code: z.ZodIssueCode.custom,
      message: 'Poll length must be between 5 minutes and 7 days.',
      path: ['minutes'],
    });
  }

  const imageCount = value.options.filter((option) => option.image instanceof File).length;
  if (imageCount > 0 && imageCount !== value.options.length) {
    ctx.addIssue({
      code: z.ZodIssueCode.custom,
      message: 'Add images to every choice or remove them all.',
      path: ['options'],
    });
  }
});

type PollFormValues = z.infer<typeof pollSchema>;

const defaultPollValues: PollFormValues = {
  enabled: false,
  options: [
    { label: '', image: undefined },
    { label: '', image: undefined },
  ],
  days: 1,
  hours: 0,
  minutes: 0,
};

function getPreviewKind(file: File): PreviewKind {
  if (file.type.startsWith('image/')) return 'image';
  if (file.type.startsWith('video/')) return 'video';
  return 'file';
}

function countRunes(value: string): number {
  return Array.from(value).length;
}

// X-style circular character-count indicator. Ring fills as the user types
// (var(--accent)), turns amber within the last 20 chars, coral once over the
// limit. The remaining count appears only when near/over, like X.
function CharCountRing({ count, max }: { count: number; max: number }) {
  const remaining = max - count;
  const isOver = remaining < 0;
  const isNear = remaining <= 20;
  const fraction = Math.min(count / max, 1);
  const size = isNear ? 28 : 22;
  const strokeWidth = 2.5;
  const radius = (size - strokeWidth) / 2;
  const circumference = 2 * Math.PI * radius;
  const ringColor = isOver ? 'var(--coral)' : isNear ? 'var(--amber)' : 'var(--accent)';

  return (
    <div className="char-ring" style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
      {/* Hover-revealed full ratio (used/max), shown even when not near the limit */}
      <span
        className="char-ring-count"
        style={{
          fontSize: 13,
          fontVariantNumeric: 'tabular-nums',
          color: isOver ? 'var(--coral)' : 'var(--text-secondary)',
          whiteSpace: 'nowrap',
        }}
      >
        {count}/{max}
      </span>
      {isNear && (
        <span
          style={{
            fontSize: 13,
            fontVariantNumeric: 'tabular-nums',
            color: isOver ? 'var(--coral)' : 'var(--text-secondary)',
          }}
        >
          {remaining}
        </span>
      )}
      <div className="char-ring-svg" style={{ display: 'inline-flex', flexShrink: 0 }}>
        <svg width={size} height={size} style={{ transform: 'rotate(-90deg)' }} aria-hidden>
          <circle cx={size / 2} cy={size / 2} r={radius} fill="none" stroke="var(--border)" strokeWidth={strokeWidth} />
          <circle
            cx={size / 2}
            cy={size / 2}
            r={radius}
            fill="none"
            stroke={ringColor}
            strokeWidth={strokeWidth}
            strokeLinecap="round"
            strokeDasharray={`${circumference * fraction} ${circumference}`}
          />
        </svg>
      </div>
    </div>
  );
}

function buildPollDuration(values: Pick<PollFormValues, 'days' | 'hours' | 'minutes'>): number {
  return values.days * 24 * 60 * 60 + values.hours * 60 * 60 + values.minutes * 60;
}

export function PostComposer({ placeholder = 'What is happening?!', parentId, formId, autoFocus = false, onSuccess, preselectedEventId, preselectedEventTitle, preselectedIsOfficialEvent }: PostComposerProps) {
  const isReply = parentId !== undefined;
  const queryClient = useQueryClient();
  const user = useAuthStore((state) => state.user);
  const token = useAuthStore((state) => state.token);
  const { data: profile } = useMyProfile();
  const { data: joinedCommData } = useJoinedCommunities();
  const communities = joinedCommData?.data ?? [];
  const { data: joinedEvents = [] } = useMyJoinedEventItems();

  const fileInputRef = useRef<HTMLInputElement | null>(null);
  const textareaRef = useRef<HTMLTextAreaElement | null>(null);
  const emojiPickerRef = useRef<HTMLDivElement | null>(null);
  const audienceMenuRef = useRef<HTMLDivElement | null>(null);
  const replyPermMenuRef = useRef<HTMLDivElement | null>(null);
  const previewsRef = useRef<FilePreview[]>([]);
  const previewIdRef = useRef(0);
  const pollOptionInputRefs = useRef<Record<string, HTMLInputElement | null>>({});
  const pollImageUrlsRef = useRef<Record<string, string>>({});

  const [content, setContent] = useState('');
  const [textareaEl, setTextareaEl] = useState<HTMLTextAreaElement | null>(null);
  const [mentionState, setMentionState] = useState<{ query: string; start: number; end: number } | null>(null);
  const [mentionIndex, setMentionIndex] = useState(0);
  const mentionResultsRef = useRef<MentionUser[]>([]);
  const pickedMentionsRef = useRef<Map<string, string>>(new Map());
  const [previews, setPreviews] = useState<FilePreview[]>([]);
  const [compressing, setCompressing] = useState(false);
  const [pollImageUrls, setPollImageUrls] = useState<Record<string, string>>({});
  const [focusedPollOption, setFocusedPollOption] = useState<number | null>(null);

  // Audience
  const [selectedCommunity, setSelectedCommunity] = useState<CommunityData | null>(null);
  const [selectedEvent, setSelectedEvent] = useState<{ id: string; title: string; banner?: string } | null>(
    preselectedEventId ? { id: preselectedEventId, title: preselectedEventTitle ?? '' } : null
  );
  const [showAudienceMenu, setShowAudienceMenu] = useState(false);

  // Reply permission
  const [replyPermission, setReplyPermission] = useState<'EVERYONE' | 'FOLLOWING' | 'MUTUAL'>('EVERYONE');
  const [showReplyPermMenu, setShowReplyPermMenu] = useState(false);

  // Emoji / GIF
  const [showEmojiPicker, setShowEmojiPicker] = useState(false);
  const [showGifPicker, setShowGifPicker] = useState(false);
  const [gifFetching, setGifFetching] = useState(false);

  const pollForm = useForm<PollFormValues>({
    resolver: zodResolver(pollSchema),
    defaultValues: defaultPollValues,
    mode: 'onChange',
  });
  const pollFields = useFieldArray({
    control: pollForm.control,
    name: 'options',
  });
  const pollEnabled = useWatch({
    control: pollForm.control,
    name: 'enabled',
    defaultValue: false,
  });
  const pollOptions = useWatch({
    control: pollForm.control,
    name: 'options',
    defaultValue: defaultPollValues.options,
  });
  const pollDays = useWatch({
    control: pollForm.control,
    name: 'days',
    defaultValue: defaultPollValues.days,
  });
  const pollHours = useWatch({
    control: pollForm.control,
    name: 'hours',
    defaultValue: defaultPollValues.hours,
  });
  const pollMinutes = useWatch({
    control: pollForm.control,
    name: 'minutes',
    defaultValue: defaultPollValues.minutes,
  });

  useEffect(() => {
    previewsRef.current = previews;
  }, [previews]);

  useEffect(() => {
    pollImageUrlsRef.current = pollImageUrls;
  }, [pollImageUrls]);

  useEffect(() => {
    return () => {
      previewsRef.current.forEach((p) => URL.revokeObjectURL(p.url));
      Object.values(pollImageUrlsRef.current).forEach((url) => URL.revokeObjectURL(url));
    };
  }, []);

  // Close dropdowns on outside click
  useEffect(() => {
    if (!showEmojiPicker) return;
    const handler = (e: MouseEvent) => {
      if (emojiPickerRef.current && !emojiPickerRef.current.contains(e.target as Node)) {
        setShowEmojiPicker(false);
      }
    };
    document.addEventListener('mousedown', handler);
    return () => document.removeEventListener('mousedown', handler);
  }, [showEmojiPicker]);

  useEffect(() => {
    if (!showAudienceMenu) return;
    const handler = (e: MouseEvent) => {
      if (audienceMenuRef.current && !audienceMenuRef.current.contains(e.target as Node)) {
        setShowAudienceMenu(false);
      }
    };
    document.addEventListener('mousedown', handler);
    return () => document.removeEventListener('mousedown', handler);
  }, [showAudienceMenu]);

  useEffect(() => {
    if (!showReplyPermMenu) return;
    const handler = (e: MouseEvent) => {
      if (replyPermMenuRef.current && !replyPermMenuRef.current.contains(e.target as Node)) {
        setShowReplyPermMenu(false);
      }
    };
    document.addEventListener('mousedown', handler);
    return () => document.removeEventListener('mousedown', handler);
  }, [showReplyPermMenu]);

  const avatarSrc = profile?.avatar ?? null;
  const selectedFiles = previews.map((p) => p.file);
  const normalizedContent = content.trim();
  // Count trimmed runes to match the backend (it TrimSpace-s then RuneCount-s).
  const contentLength = countRunes(normalizedContent);
  const isOverLimit = contentLength > THREAD_CONTENT_MAX;
  const pollDurationSeconds = buildPollDuration({ days: pollDays, hours: pollHours, minutes: pollMinutes });
  const rawOptionsError = pollForm.formState.errors.options;
  const pollOptionsError =
    !Array.isArray(rawOptionsError) && typeof rawOptionsError?.message === 'string'
      ? rawOptionsError.message
      : undefined;

  function revokePollImage(key: string) {
    setPollImageUrls((current) => {
      const next = { ...current };
      const url = next[key];
      if (url) {
        URL.revokeObjectURL(url);
        delete next[key];
      }
      return next;
    });
  }

  function resetPollComposer() {
    Object.values(pollImageUrlsRef.current).forEach((url) => URL.revokeObjectURL(url));
    pollImageUrlsRef.current = {};
    setPollImageUrls({});
    Object.values(pollOptionInputRefs.current).forEach((input) => {
      if (input) {
        input.value = '';
      }
    });
    pollForm.reset(defaultPollValues);
  }

  // Regular thread mutation
  const mutation = useMutation<ThreadResponse, Error, ThreadMutationParams, MutateContext | undefined>({
    mutationFn: async (params) => {
      if (token === null) throw new Error('Authentication token is required.');
      return createThread(params, token);
    },
    onMutate: async (params) => {
      const now = new Date().toISOString();

      if (isReply) {
        await queryClient.cancelQueries({ queryKey: ['thread-replies', parentId] });
        await queryClient.cancelQueries({ queryKey: ['thread-root', parentId] });
        const previousReplies = queryClient.getQueriesData({ queryKey: ['thread-replies', parentId] });

        const optimisticReply: ThreadItem = {
          type: 'THREAD',
          id: -Date.now(),
          parent_id: parentId ?? null,
          root_id: null,
          community: undefined,
          content: params.content,
          created_at: now,
          updated_at: now,
          time_ago: 'now',
          author: {
            id: user?.id ?? 0,
            name: profile?.name ?? '',
            username: user?.username ?? '',
            avatar_url: profile?.avatar ?? null,
            faculty: undefined,
          },
          stats: { likes: 0, reposts: 0, bookmarks: 0, comments: 0, shares: 0 },
          media: [],
          is_liked: false,
          is_bookmarked: false,
          is_reposted: false,
          is_pin: false,
        };

        queryClient.setQueriesData<ThreadItem | undefined>(
          { queryKey: ['thread-root', parentId] },
          (old) => {
            if (!old?.stats) return old;
            return { ...old, stats: { ...old.stats, comments: old.stats.comments + 1 } };
          }
        );

        queryClient.setQueriesData<{ pages: Array<{ data: ThreadItem[] }> } | undefined>(
          { queryKey: ['thread-replies', parentId] },
          (old) => {
            if (!old?.pages) return old;
            const lastPage = old.pages[old.pages.length - 1];
            if (!lastPage) return old;
            return {
              ...old,
              pages: [
                ...old.pages.slice(0, -1),
                { ...lastPage, data: [...lastPage.data, optimisticReply] },
              ],
            };
          }
        );

        const savedContent = content;
        setContent('');
        return { previousReplies, savedContent };
      } else {
        await queryClient.cancelQueries({ queryKey: ['threads', 'feed'] });
        const previousFeed = queryClient.getQueriesData({ queryKey: ['threads', 'feed'] });

        const optimisticThread: ThreadItem = {
          type: 'THREAD',
          id: -Date.now(),
          parent_id: null,
          root_id: null,
          community: undefined,
          content: params.content,
          created_at: now,
          updated_at: now,
          time_ago: 'now',
          author: {
            id: user?.id ?? 0,
            name: profile?.name ?? '',
            username: user?.username ?? '',
            avatar_url: profile?.avatar ?? null,
            faculty: undefined,
          },
          stats: { likes: 0, reposts: 0, bookmarks: 0, comments: 0, shares: 0 },
          media: [],
          is_liked: false,
          is_bookmarked: false,
          is_reposted: false,
          is_pin: false,
        };

        queryClient.setQueriesData<{ pages: Array<{ data: ThreadItem[]; meta: { total: number } }> } | undefined>(
          { queryKey: ['threads', 'feed'] },
          (old) => {
            if (!old?.pages?.[0]) return old;
            const firstPage = old.pages[0];
            return {
              ...old,
              pages: [
                { ...firstPage, data: [optimisticThread, ...firstPage.data], meta: { ...firstPage.meta, total: firstPage.meta.total + 1 } },
                ...old.pages.slice(1),
              ],
            };
          }
        );

        const savedContent = content;
        setContent('');
        return { previousFeed, savedContent };
      }
    },
    onError: (_err, _params, context) => {
      if (context) {
        if (context.previousReplies) {
          for (const [key, data] of context.previousReplies) {
            queryClient.setQueryData(key, data);
          }
        }
        if (context.previousFeed) {
          for (const [key, data] of context.previousFeed) {
            queryClient.setQueryData(key, data);
          }
        }
        setContent(context.savedContent);
      }
    },
    onSuccess: async () => {
      if (isReply) {
        await Promise.all([
          queryClient.invalidateQueries({ queryKey: ['threads', 'feed'] }),
          queryClient.invalidateQueries({ queryKey: ['threads'] }),
          queryClient.invalidateQueries({ queryKey: ['thread-root', parentId] }),
          queryClient.invalidateQueries({ queryKey: ['thread-replies', parentId] }),
          queryClient.invalidateQueries({ queryKey: ['thread', parentId] }),
          // Also refresh any currently-open chain view: a reply to a
          // descendant of the current anchor (e.g. a reply-of-reply in the
          // self-thread below) needs the chain query keyed by the *anchor's*
          // id to refetch — not just the direct parent's.
          queryClient.invalidateQueries({ queryKey: ['thread-replies'] }),
          queryClient.invalidateQueries({ queryKey: ['thread-root'] }),
        ]);
      } else {
        await Promise.all([
          queryClient.invalidateQueries({ queryKey: ['threads', 'feed'] }),
          queryClient.invalidateQueries({ queryKey: ['threads'] }),
        ]);
      }
    },
  });

  // Community thread mutation
  const communityMutation = useMutation<
    CommunityMessageResponse,
    Error,
    { communityId: number; content: string; files: File[] }
  >({
    mutationFn: async ({ communityId, content: c, files }) => {
      if (!token) throw new Error('Authentication token is required.');
      return createCommunityThread(communityId, { content: c, files }, token);
    },
    onSuccess: (_, { communityId }) => {
      void queryClient.invalidateQueries({ queryKey: ['community', communityId, 'threads'] });
      void queryClient.invalidateQueries({ queryKey: ['communities', 'threads', 'feed'] });
      void queryClient.invalidateQueries({ queryKey: ['threads', 'feed'] });
      void queryClient.invalidateQueries({ queryKey: ['threads'] });
    },
    onError: (err) => {
      toast.error(err.message || 'Failed to post.');
    },
  });

  // Event thread create (official update / event discussion). Wrapped in a
  // mutation so the Post button shows pending state and the event thread lists
  // refresh on success. Invalidating ['event', eventId] prefix-matches the
  // useEventPosts keys (['event', eventId, 'official'|'discussion', size]).
  const eventMutation = useMutation<
    { message: string },
    Error,
    { eventId: string; content: string; files: File[]; isOfficial: boolean }
  >({
    mutationFn: async ({ eventId, content: c, files, isOfficial }) => {
      if (!token) throw new Error('Not authenticated.');
      return createEventThread({ content: c, files, eventId, isOfficial }, token);
    },
    onSuccess: (_data, { eventId }) => {
      void queryClient.invalidateQueries({ queryKey: ['event', eventId] });
    },
    onError: (err) => {
      toast.error(err.message || 'Failed to post.');
    },
  });

  const isPending = mutation.isPending || communityMutation.isPending || eventMutation.isPending;
  const isError = mutation.isError && !communityMutation.isError;
  const errorMessage = mutation.error?.message ?? '';

  const canSubmit =
    token !== null &&
    !isPending &&
    !compressing &&
    !gifFetching &&
    !isOverLimit &&
    (normalizedContent.length > 0 || selectedFiles.length > 0 || (pollEnabled && !isReply));

  async function handleFilesChange(event: ChangeEvent<HTMLInputElement>) {
    const incoming = Array.from(event.target.files ?? []);
    event.target.value = '';
    if (incoming.length === 0) return;
    setCompressing(true);
    try {
      const ready = await compressImages(incoming);
      const oversized = ready.filter(
        (f) => f.type.startsWith('image/') && f.size > IMAGE_MAX_BYTES.media,
      );
      if (oversized.length > 0) {
        toast.error(
          `${oversized.length} image${oversized.length > 1 ? 's' : ''} could not be compressed to the size limit and ${oversized.length > 1 ? 'were' : 'was'} removed.`,
        );
      }
      const accepted = ready.filter((f) => !oversized.includes(f));
      setPreviews((cur) => [
        ...cur,
        ...accepted.map((file) => ({
          id: `pv-${previewIdRef.current++}`,
          file,
          kind: getPreviewKind(file),
          url: URL.createObjectURL(file),
        })),
      ]);
    } finally {
      setCompressing(false);
    }
  }

  function removeSelectedFile(id: string) {
    setPreviews((cur) => {
      const toRemove = cur.find((p) => p.id === id);
      if (toRemove) URL.revokeObjectURL(toRemove.url);
      return cur.filter((p) => p.id !== id);
    });
  }

  function handleSelectAudience(community: CommunityData | null) {
    if (community && pollEnabled) {
      toast.error('Polls can only be posted to Everyone with the current backend.');
      return;
    }
    setSelectedCommunity(community);
    setSelectedEvent(null);
    setShowAudienceMenu(false);
  }

  function handleSelectEvent(event: { id: string; title: string; banner?: string } | null) {
    if (event && pollEnabled) {
      toast.error('Polls can only be posted to Everyone.');
      return;
    }
    setSelectedEvent(event);
    setSelectedCommunity(null);
    setShowAudienceMenu(false);
  }

  function handleAddPoll() {
    if (isReply) {
      return;
    }

    if (selectedCommunity || selectedEvent) {
      toast.error('Polls can only be posted to Everyone with the current backend.');
      return;
    }

    pollForm.setValue('enabled', true, { shouldDirty: true, shouldValidate: true });
  }

  function handleRemovePoll() {
    resetPollComposer();
  }

  async function handlePollImageChange(index: number, fieldId: string, event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    if (!file) {
      return;
    }

    if (file.size > IMAGE_MAX_BYTES.raw) {
      toast.error('Poll option images must be 5 MB or smaller.');
      event.target.value = '';
      return;
    }

    revokePollImage(fieldId);
    const url = URL.createObjectURL(file);
    setPollImageUrls((current) => ({ ...current, [fieldId]: url }));
    pollForm.setValue(`options.${index}.image`, file, {
      shouldDirty: true,
      shouldValidate: true,
    });
    event.target.value = '';
  }

  function handleRemovePollImage(index: number, fieldId: string) {
    revokePollImage(fieldId);
    pollForm.setValue(`options.${index}.image`, undefined, {
      shouldDirty: true,
      shouldValidate: true,
    });

    const input = pollOptionInputRefs.current[fieldId];
    if (input) {
      input.value = '';
    }
  }

  function handleRemovePollOption(index: number) {
    const field = pollFields.fields[index];
    if (!field) {
      return;
    }

    revokePollImage(field.id);
    pollFields.remove(index);
  }

  function detectMentionAt(text: string, caret: number): { query: string; start: number; end: number } | null {
    let i = caret - 1;
    while (i >= 0 && /[a-zA-Z0-9_.]/.test(text[i])) i--;
    if (i < 0 || text[i] !== '@') return null;
    const before = i === 0 ? '' : text[i - 1];
    if (before && !/\s/.test(before)) return null;
    const query = text.slice(i + 1, caret);
    if (query.length > 30) return null;
    return { query, start: i, end: caret };
  }

  function handleContentChange(e: ChangeEvent<HTMLTextAreaElement>) {
    const value = e.target.value;
    setContent(value);
    const caret = e.target.selectionStart ?? value.length;
    const detected = detectMentionAt(value, caret);
    if (detected) {
      setMentionState(detected);
      setMentionIndex(0);
    } else if (mentionState) {
      setMentionState(null);
    }
  }

  const insertMention = useCallback((user: MentionUser) => {
    const el = textareaRef.current;
    const state = mentionState;
    if (!state) return;
    const insertion = `@${user.username} `;
    setContent((prev) => prev.slice(0, state.start) + insertion + prev.slice(state.end));
    pickedMentionsRef.current.set(user.username, user.user_id);
    setMentionState(null);
    setMentionIndex(0);
    requestAnimationFrame(() => {
      if (!el) return;
      el.focus();
      const pos = state.start + insertion.length;
      el.setSelectionRange(pos, pos);
    });
  }, [mentionState]);

  function handleTextareaKeyDown(e: ReactKeyboardEvent<HTMLTextAreaElement>) {
    if (!mentionState) return;
    const results = mentionResultsRef.current;
    if (e.key === 'Escape') {
      e.preventDefault();
      setMentionState(null);
      return;
    }
    if (results.length === 0) return;
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      setMentionIndex((i) => (i + 1) % results.length);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      setMentionIndex((i) => (i - 1 + results.length) % results.length);
    } else if (e.key === 'Enter' || e.key === 'Tab') {
      e.preventDefault();
      const target = results[Math.min(mentionIndex, results.length - 1)];
      if (target) insertMention(target);
    }
  }

  const handleMentionResults = useCallback((results: MentionUser[]) => {
    mentionResultsRef.current = results;
    setMentionIndex((i) => (results.length === 0 ? 0 : Math.min(i, results.length - 1)));
  }, []);

  function transformMentionsForSubmit(text: string): string {
    return encodeMentions(text, pickedMentionsRef.current);
  }

  function handleEmojiClick(emojiData: EmojiClickData) {
    const el = textareaRef.current;
    if (!el) {
      setContent((prev) => prev + emojiData.emoji);
    } else {
      const start = el.selectionStart ?? content.length;
      const end = el.selectionEnd ?? content.length;
      const next = content.slice(0, start) + emojiData.emoji + content.slice(end);
      setContent(next);
      requestAnimationFrame(() => {
        el.focus();
        const pos = start + emojiData.emoji.length;
        el.setSelectionRange(pos, pos);
      });
    }
    setShowEmojiPicker(false);
  }

  async function handleGifSelect(gifUrl: string) {
    setShowGifPicker(false);
    setGifFetching(true);
    try {
      const res = await fetch(gifUrl);
      const blob = await res.blob();
      const file = new File([blob], `gif-${Date.now()}.gif`, { type: blob.type || 'image/gif' });
      const url = URL.createObjectURL(file);
      setPreviews((cur) => [...cur, { id: `pv-${previewIdRef.current++}`, file, kind: 'image', url }]);
    } catch {
      // silently ignore if CORS blocks
    } finally {
      setGifFetching(false);
    }
  }

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!canSubmit) return;

    if (pollEnabled) {
      const valid = await pollForm.trigger();
      if (!valid) {
        return;
      }
    }

    const submitContent = transformMentionsForSubmit(normalizedContent);

    try {
      if (!isReply && selectedEvent) {
        await eventMutation.mutateAsync({
          eventId: selectedEvent.id,
          content: submitContent,
          files: selectedFiles,
          isOfficial: preselectedIsOfficialEvent ?? false,
        });
      } else if (!isReply && selectedCommunity) {
        await communityMutation.mutateAsync({
          communityId: selectedCommunity.community_id,
          content: submitContent,
          files: selectedFiles,
        });
      } else {
        const pollValues = pollForm.getValues();
        await mutation.mutateAsync({
          content: submitContent,
          files: selectedFiles,
          isPrivate: false,
          ...(pollEnabled && {
            poll: {
              question: '',
              options: pollValues.options.map((option) => ({
                label: option.label.trim(),
                image: option.image,
              })),
              durationSeconds: buildPollDuration(pollValues),
            },
          }),
          ...(isReply && { parentId }),
          ...(!isReply && { replyPermission }),
        });
      }
      if (!isReply) setContent('');
      pickedMentionsRef.current.clear();
      setMentionState(null);
      previews.forEach((p) => URL.revokeObjectURL(p.url));
      setPreviews([]);
      if (!isReply) {
        resetPollComposer();
        setReplyPermission('EVERYONE');
        if (!preselectedEventId) setSelectedEvent(null);
      }
      if (fileInputRef.current) fileInputRef.current.value = '';
      onSuccess?.();
    } catch {
      // Mutation state already exposes the error.
    }
  }

  const inputId = `composer-files-${parentId ?? 'new'}`;

  return (
    <form
      id={formId}
      onSubmit={(e) => void handleSubmit(e)}
      style={{
        padding: '16px 20px',
        borderBottom: '1px solid var(--border)',
        background: 'var(--bg-card)',
        position: 'relative',
      }}
    >
      <div style={{ display: 'flex', gap: 12, alignItems: 'flex-start' }}>
        <Avatar username={user?.username ?? ''} avatarUrl={avatarSrc} size="md" />

        <div style={{ flex: 1, minWidth: 0 }}>

          {/* Audience selector — new posts only */}
          {!isReply && (
            <div style={{ position: 'relative', display: 'inline-block', marginBottom: 8 }} ref={audienceMenuRef}>
              <button
                type="button"
                className="pill-accent"
                onClick={() => setShowAudienceMenu((v) => !v)}
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: 6,
                  padding: '4px 10px',
                  borderRadius: 20,
                  border: '1px solid var(--accent)',
                  background: 'transparent',
                  color: 'var(--accent)',
                  fontSize: 13,
                  fontWeight: 600,
                  cursor: 'pointer',
                  fontFamily: 'inherit',
                }}
              >
                {selectedEvent ? (
                  <>
                    <CalendarDays size={13} />
                    {selectedEvent.title}
                  </>
                ) : selectedCommunity ? (
                  <>
                    <Users size={13} />
                    {selectedCommunity.name}
                  </>
                ) : (
                  <>
                    <Globe size={13} />
                    Everyone
                  </>
                )}
                <ChevronDown size={13} />
              </button>

              {showAudienceMenu && (
                <div
                  style={{
                    position: 'absolute',
                    top: 'calc(100% + 6px)',
                    left: 0,
                    minWidth: 240,
                    maxHeight: 360,
                    overflowY: 'auto',
                    background: 'var(--bg-card)',
                    border: '1px solid var(--border)',
                    borderRadius: 16,
                    boxShadow: '0 4px 24px rgba(0,0,0,0.22)',
                    zIndex: 60,
                  }}
                >
                  <div style={{ padding: '14px 16px 8px', fontSize: 16, fontWeight: 700, color: 'var(--text)' }}>
                    Choose audience
                  </div>

                  {/* Everyone option */}
                  <button
                    type="button"
                    className="dropdown-row"
                    onClick={() => { handleSelectAudience(null); handleSelectEvent(null); }}
                    style={{
                      width: '100%',
                      display: 'flex',
                      alignItems: 'center',
                      gap: 12,
                      padding: '10px 16px',
                      background: selectedCommunity === null && selectedEvent === null ? 'var(--bg-subtle)' : 'transparent',
                      border: 'none',
                      cursor: 'pointer',
                      textAlign: 'left',
                      fontFamily: 'inherit',
                    }}
                  >
                    <div style={{
                      width: 40, height: 40, borderRadius: '50%',
                      background: 'var(--accent)',
                      display: 'flex', alignItems: 'center', justifyContent: 'center',
                      flexShrink: 0,
                    }}>
                      <Globe size={20} color="#fff" />
                    </div>
                    <span style={{ flex: 1, fontSize: 15, fontWeight: 600, color: 'var(--text)' }}>Everyone</span>
                    {selectedCommunity === null && selectedEvent === null && <Check size={16} style={{ color: 'var(--accent)', flexShrink: 0 }} />}
                  </button>

                  {communities.length > 0 && (
                    <>
                      <div style={{ padding: '8px 16px 4px', fontSize: 16, fontWeight: 700, color: 'var(--text)' }}>
                        My Communities
                      </div>
                      {communities.map((c) => (
                        <button
                          key={c.community_id}
                          type="button"
                          className="dropdown-row"
                          onClick={() => handleSelectAudience(c)}
                          style={{
                            width: '100%',
                            display: 'flex',
                            alignItems: 'center',
                            gap: 12,
                            padding: '10px 16px',
                            background: selectedCommunity?.community_id === c.community_id ? 'var(--bg-subtle)' : 'transparent',
                            border: 'none',
                            cursor: 'pointer',
                            textAlign: 'left',
                            fontFamily: 'inherit',
                          }}
                        >
                          <div style={{ position: 'relative', width: 56, height: 40, borderRadius: 8, overflow: 'hidden', flexShrink: 0, background: 'var(--bg-subtle)' }}>
                            {c.banner_url ? (
                              // eslint-disable-next-line @next/next/no-img-element
                              <img src={c.banner_url} alt="" style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }} />
                            ) : (
                              <div style={{ width: '100%', height: '100%', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
                                <Users size={18} style={{ color: 'var(--text-muted)' }} />
                              </div>
                            )}
                          </div>
                          <div style={{ flex: 1, minWidth: 0 }}>
                            <div style={{ fontSize: 15, fontWeight: 600, color: 'var(--text)', overflow: 'hidden', whiteSpace: 'nowrap', textOverflow: 'ellipsis' }}>{c.name}</div>
                            <div style={{ fontSize: 12, color: 'var(--text-muted)' }}>
                              {c.member_count >= 1000
                                ? `${(c.member_count / 1000).toFixed(1)}K`
                                : c.member_count} Members
                            </div>
                          </div>
                          {selectedCommunity?.community_id === c.community_id && (
                            <Check size={16} style={{ color: 'var(--accent)', flexShrink: 0 }} />
                          )}
                        </button>
                      ))}
                    </>
                  )}
                  {joinedEvents.length > 0 && (
                    <>
                      <div style={{ padding: '8px 16px 4px', fontSize: 16, fontWeight: 700, color: 'var(--text)' }}>
                        My Events
                      </div>
                      {joinedEvents.map((e) => (
                        <button
                          key={e.id}
                          type="button"
                          className="dropdown-row"
                          onClick={() => handleSelectEvent({ id: e.id, title: e.title, banner: e.banner })}
                          style={{
                            width: '100%',
                            display: 'flex',
                            alignItems: 'center',
                            gap: 12,
                            padding: '10px 16px',
                            background: selectedEvent?.id === e.id ? 'var(--bg-subtle)' : 'transparent',
                            border: 'none',
                            cursor: 'pointer',
                            textAlign: 'left',
                            fontFamily: 'inherit',
                          }}
                        >
                          <div style={{ position: 'relative', width: 56, height: 40, borderRadius: 8, overflow: 'hidden', flexShrink: 0, background: 'var(--bg-subtle)' }}>
                            {e.banner ? (
                              // eslint-disable-next-line @next/next/no-img-element
                              <img src={e.banner} alt="" style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }} />
                            ) : (
                              <div style={{ width: '100%', height: '100%', display: 'flex', alignItems: 'center', justifyContent: 'center' }}>
                                <CalendarDays size={18} style={{ color: 'var(--text-tertiary)' }} />
                              </div>
                            )}
                          </div>
                          <div style={{ flex: 1, minWidth: 0 }}>
                            <div style={{ fontSize: 15, fontWeight: 600, color: 'var(--text)', overflow: 'hidden', whiteSpace: 'nowrap', textOverflow: 'ellipsis' }}>{e.title}</div>
                            <div style={{ fontSize: 12, color: 'var(--text-tertiary)', textTransform: 'capitalize' }}>{e.type}</div>
                          </div>
                          {selectedEvent?.id === e.id && <Check size={16} style={{ color: 'var(--accent)', flexShrink: 0 }} />}
                        </button>
                      ))}
                    </>
                  )}
                  <div style={{ height: 8 }} />
                </div>
              )}
            </div>
          )}

          <textarea
            ref={(el) => {
              textareaRef.current = el;
              setTextareaEl(el);
            }}
            value={content}
            onChange={handleContentChange}
            onKeyDown={handleTextareaKeyDown}
            onSelect={(e) => {
              const el = e.currentTarget;
              const detected = detectMentionAt(el.value, el.selectionStart ?? 0);
              if (detected) {
                if (
                  !mentionState ||
                  mentionState.query !== detected.query ||
                  mentionState.start !== detected.start
                ) {
                  setMentionState(detected);
                  setMentionIndex(0);
                }
              } else if (mentionState) {
                setMentionState(null);
              }
            }}
            placeholder={placeholder}
            autoFocus={autoFocus}
            rows={isReply ? 2 : 2}
            style={{
              width: '100%',
              resize: 'none',
              minHeight: isReply ? 48 : 48,
              background: 'transparent',
              border: 'none',
              outline: 'none',
              color: 'var(--text)',
              fontSize: 15,
              lineHeight: 1.6,
              fontFamily: 'inherit',
              padding: '12px 14px 10px',
            }}
          />

          {mentionState && (
            <MentionAutocomplete
              query={mentionState.query}
              anchorEl={textareaEl}
              mentionStart={mentionState.start}
              caretIndex={mentionState.end}
              activeIndex={mentionIndex}
              onActiveIndexChange={setMentionIndex}
              onSelect={insertMention}
              onClose={() => setMentionState(null)}
              onResults={handleMentionResults}
            />
          )}

          {previews.length > 0 && (
            <div
              style={{
                display: 'grid',
                gridTemplateColumns: 'repeat(auto-fit, minmax(140px, 1fr))',
                gap: 10,
                marginBottom: 12,
              }}
            >
              {previews.map((preview) => (
                <div
                  key={preview.id}
                  style={{
                    position: 'relative',
                    borderRadius: 12,
                    overflow: 'hidden',
                    border: '1px solid var(--border)',
                    background: 'var(--bg-subtle)',
                    minHeight: 140,
                    maxHeight: 220,
                  }}
                >
                  {preview.kind === 'video' ? (
                    <video
                      src={preview.url}
                      muted
                      playsInline
                      controls
                      style={{ width: '100%', height: '100%', display: 'block', objectFit: 'cover' }}
                    />
                  ) : preview.kind === 'image' ? (
                    // eslint-disable-next-line @next/next/no-img-element
                    <img
                      src={preview.url}
                      alt={preview.file.name}
                      style={{ width: '100%', height: '100%', display: 'block', objectFit: 'cover' }}
                    />
                  ) : (
                    <div
                      style={{
                        minHeight: 140,
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'center',
                        color: 'var(--text-tertiary)',
                        fontSize: 13,
                        padding: 16,
                        textAlign: 'center',
                        lineHeight: 1.5,
                      }}
                    >
                      {preview.file.name}
                    </div>
                  )}
                  <button
                    type="button"
                    onClick={() => removeSelectedFile(preview.id)}
                    aria-label={`Remove ${preview.file.name}`}
                    style={{
                      position: 'absolute',
                      top: 8,
                      right: 8,
                      width: 28,
                      height: 28,
                      borderRadius: '50%',
                      border: '1px solid rgba(255,255,255,0.22)',
                      background: 'rgba(0,0,0,0.55)',
                      color: '#fff',
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      cursor: 'pointer',
                    }}
                  >
                    <X size={14} />
                  </button>
                </div>
              ))}
            </div>
          )}

          {pollEnabled && !isReply && (
            <div
              style={{
                marginBottom: 12,
                border: '1px solid var(--border)',
                borderRadius: 16,
                overflow: 'hidden',
                background: 'var(--bg-card)',
              }}
            >
              <div style={{ padding: '14px 14px 0', display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 12 }}>
                <div style={{ fontSize: 14, fontWeight: 700, color: 'var(--text)' }}>Poll</div>
                <div style={{ fontSize: 12, color: 'var(--text-tertiary)' }}>Up to {MAX_POLL_OPTIONS} choices</div>
              </div>

              <div style={{ padding: '10px 14px 14px', display: 'flex', flexDirection: 'column', gap: 10 }}>
                {pollFields.fields.map((field, index) => {
                  const optionValue = pollOptions?.[index];
                  const labelValue = optionValue?.label ?? '';
                  const imageUrl = pollImageUrls[field.id];


                  return (
                    <div key={field.id}>
                      <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                        <input
                          ref={(node) => {
                            pollOptionInputRefs.current[field.id] = node;
                          }}
                          type="file"
                          accept="image/*"
                          onChange={(event) => void handlePollImageChange(index, field.id, event)}
                          style={{ display: 'none' }}
                        />
                        <div style={{ position: 'relative', flexShrink: 0 }}>
                          <button
                            type="button"
                            onClick={() => pollOptionInputRefs.current[field.id]?.click()}
                            aria-label={`Add image to choice ${index + 1}`}
                            className={imageUrl ? undefined : 'poll-image-btn-empty'}
                            style={{
                              width: 68,
                              height: 68,
                              borderRadius: 12,
                              border: '1px solid var(--border)',
                              background: imageUrl ? 'transparent' : 'var(--bg-subtle)',
                              color: imageUrl ? 'transparent' : 'var(--text-secondary)',
                              display: 'inline-flex',
                              alignItems: 'center',
                              justifyContent: 'center',
                              overflow: 'hidden',
                              cursor: 'pointer',
                              position: 'relative',
                              transition: 'background 0.12s ease',
                            }}
                          >
                            {imageUrl ? (
                              // eslint-disable-next-line @next/next/no-img-element
                              <img
                                src={imageUrl}
                                alt=""
                                style={{ width: '100%', height: '100%', objectFit: 'cover', display: 'block' }}
                              />
                            ) : (
                              <ImagePlus size={18} />
                            )}
                          </button>
                          {imageUrl && (
                            <button
                              type="button"
                              onClick={(e) => { e.stopPropagation(); handleRemovePollImage(index, field.id); }}
                              aria-label={`Remove image from choice ${index + 1}`}
                              style={{
                                position: 'absolute',
                                top: -6,
                                right: -6,
                                width: 18,
                                height: 18,
                                borderRadius: '50%',
                                background: 'var(--text)',
                                color: 'var(--bg-card)',
                                border: 'none',
                                display: 'inline-flex',
                                alignItems: 'center',
                                justifyContent: 'center',
                                cursor: 'pointer',
                                zIndex: 1,
                              }}
                            >
                              <X size={11} />
                            </button>
                          )}
                        </div>

                        <div style={{ flex: 1, minWidth: 0, position: 'relative' }}>
                          {(() => {
                            const isActive = focusedPollOption === index || labelValue.length > 0;
                            return (
                              <>
                                <div style={{
                                  position: 'absolute',
                                  top: isActive ? 8 : '50%',
                                  transform: isActive ? 'none' : 'translateY(-50%)',
                                  left: 16,
                                  right: 16,
                                  display: 'flex',
                                  justifyContent: 'space-between',
                                  pointerEvents: 'none',
                                  zIndex: 1,
                                  transition: 'top 0.18s ease, transform 0.18s ease',
                                }}>
                                  <span style={{
                                    fontSize: isActive ? 11 : 15,
                                    color: focusedPollOption === index ? 'var(--accent)' : 'var(--text-tertiary)',
                                    fontWeight: isActive ? 500 : 400,
                                    transition: 'font-size 0.18s ease, color 0.18s ease',
                                  }}>
                                    Choice {index + 1}
                                  </span>
                                  <span style={{
                                    fontSize: 11,
                                    color: 'var(--text-tertiary)',
                                    opacity: isActive ? 1 : 0,
                                    transition: 'opacity 0.18s ease',
                                  }}>
                                    {countRunes(labelValue)} / {MAX_POLL_LABEL_LENGTH}
                                  </span>
                                </div>
                                <input
                                  placeholder=""
                                  maxLength={MAX_POLL_LABEL_LENGTH}
                                  {...pollForm.register(`options.${index}.label`)}
                                  onFocus={() => setFocusedPollOption(index)}
                                  onBlur={() => setFocusedPollOption(null)}
                                  style={{
                                    width: '100%',
                                    height: 68,
                                    paddingTop: isActive ? 22 : 0,
                                    paddingBottom: isActive ? 8 : 0,
                                    paddingLeft: 16,
                                    paddingRight: 16,
                                    borderRadius: 12,
                                    border: `1px solid ${focusedPollOption === index ? 'var(--accent)' : 'var(--border)'}`,
                                    background: 'var(--bg-card)',
                                    color: 'var(--text)',
                                    fontSize: 15,
                                    outline: 'none',
                                    transition: 'border-color 0.18s, padding-top 0.18s ease, padding-bottom 0.18s ease',
                                    fontFamily: 'inherit',
                                    boxSizing: 'border-box',
                                  }}
                                />
                              </>
                            );
                          })()}
                        </div>

                        {pollFields.fields.length > 2 && (
                          <button
                            type="button"
                            onClick={() => handleRemovePollOption(index)}
                            aria-label={`Remove choice ${index + 1}`}
                            style={{
                              width: 30,
                              height: 30,
                              borderRadius: '50%',
                              border: 'none',
                              background: 'transparent',
                              color: 'var(--text-tertiary)',
                              display: 'inline-flex',
                              alignItems: 'center',
                              justifyContent: 'center',
                              cursor: 'pointer',
                              flexShrink: 0,
                            }}
                          >
                            <X size={14} />
                          </button>
                        )}
                      </div>

                    </div>
                  );
                })}

                {pollFields.fields.length < MAX_POLL_OPTIONS && (
                  <button
                    type="button"
                    onClick={() => pollFields.append({ label: '', image: undefined })}
                    style={{
                      marginTop: 2,
                      width: 34,
                      height: 34,
                      borderRadius: '50%',
                      border: '1px solid var(--border)',
                      background: 'var(--bg-subtle)',
                      color: 'var(--text)',
                      display: 'inline-flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      cursor: 'pointer',
                    }}
                  >
                    <Plus size={16} />
                  </button>
                )}

                {pollOptionsError && (
                  <div style={{ fontSize: 12, color: 'var(--coral)' }}>
                    {pollOptionsError}
                  </div>
                )}

                <div
                  style={{
                    marginTop: 4,
                    paddingTop: 14,
                    borderTop: '1px solid var(--border)',
                  }}
                >
                  <div style={{ fontSize: 13, fontWeight: 700, color: 'var(--text)', marginBottom: 10 }}>
                    Poll length
                  </div>
                  <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, minmax(0, 1fr))', gap: 10 }}>
                    <label style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                      <span style={{ fontSize: 12, color: 'var(--text-tertiary)' }}>Days</span>
                      <select
                        value={pollDays}
                        className="poll-select"
                        onChange={(e) => {
                          const val = Number(e.target.value);
                          pollForm.setValue('days', val, { shouldDirty: true, shouldValidate: true });
                          if (val === 0 && pollHours === 0 && pollMinutes < 5) {
                            pollForm.setValue('minutes', 5, { shouldDirty: true, shouldValidate: true });
                          } else if ((val > 0 || pollHours > 0) && pollMinutes < 1) {
                            pollForm.setValue('minutes', 1, { shouldDirty: true, shouldValidate: true });
                          }
                        }}
                        style={{
                          height: 42,
                          borderRadius: 12,
                          border: '1px solid var(--border)',
                          backgroundColor: 'var(--bg-card)',
                          color: 'var(--text)',
                          padding: '0 32px 0 12px',
                          outline: 'none',
                          fontSize: 14,
                        }}
                      >
                        {Array.from({ length: 8 }, (_, v) => (
                          <option key={v} value={v}>{v}</option>
                        ))}
                      </select>
                    </label>

                    <label style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                      <span style={{ fontSize: 12, color: 'var(--text-tertiary)' }}>Hours</span>
                      <select
                        value={pollHours}
                        className="poll-select"
                        onChange={(e) => {
                          const val = Number(e.target.value);
                          pollForm.setValue('hours', val, { shouldDirty: true, shouldValidate: true });
                          if (val === 0 && pollDays === 0 && pollMinutes < 5) {
                            pollForm.setValue('minutes', 5, { shouldDirty: true, shouldValidate: true });
                          } else if ((val > 0 || pollDays > 0) && pollMinutes < 1) {
                            pollForm.setValue('minutes', 1, { shouldDirty: true, shouldValidate: true });
                          }
                        }}
                        style={{
                          height: 42,
                          borderRadius: 12,
                          border: '1px solid var(--border)',
                          backgroundColor: 'var(--bg-card)',
                          color: 'var(--text)',
                          padding: '0 32px 0 12px',
                          outline: 'none',
                          fontSize: 14,
                        }}
                      >
                        {Array.from({ length: 24 }, (_, v) => (
                          <option key={v} value={v}>{v}</option>
                        ))}
                      </select>
                    </label>

                    <label style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
                      <span style={{ fontSize: 12, color: 'var(--text-tertiary)' }}>Minutes</span>
                      <select
                        value={pollMinutes < ((pollDays > 0 || pollHours > 0) ? 1 : 5) ? ((pollDays > 0 || pollHours > 0) ? 1 : 5) : pollMinutes}
                        className="poll-select"
                        onChange={(e) => {
                          const val = Number(e.target.value);
                          pollForm.setValue('minutes', val, { shouldDirty: true, shouldValidate: true });
                        }}
                        style={{
                          height: 42,
                          borderRadius: 12,
                          border: '1px solid var(--border)',
                          backgroundColor: 'var(--bg-card)',
                          color: 'var(--text)',
                          padding: '0 32px 0 12px',
                          outline: 'none',
                          fontSize: 14,
                        }}
                      >
                        {Array.from(
                          { length: (pollDays > 0 || pollHours > 0) ? 59 : 55 },
                          (_, i) => i + ((pollDays > 0 || pollHours > 0) ? 1 : 5)
                        ).map((v) => (
                          <option key={v} value={v}>{v}</option>
                        ))}
                      </select>
                    </label>
                  </div>
                  {pollForm.formState.errors.minutes?.message && (
                    <div style={{ marginTop: 8, fontSize: 12, color: 'var(--coral)' }}>
                      {pollForm.formState.errors.minutes.message}
                    </div>
                  )}
                </div>

                <button
                  type="button"
                  onClick={handleRemovePoll}
                  style={{
                    marginTop: 4,
                    border: '1px solid var(--coral)',
                    borderRadius: 12,
                    background: 'transparent',
                    color: 'var(--coral)',
                    fontSize: 15,
                    fontWeight: 700,
                    padding: '12px 0',
                    width: '100%',
                    textAlign: 'center',
                    cursor: 'pointer',
                  }}
                >
                  Remove poll
                </button>
              </div>
            </div>
          )}

          {/* Reply permission indicator — new posts only */}
          {!isReply && (
            <div style={{ position: 'relative', marginBottom: 10 }} ref={replyPermMenuRef}>
              <button
                type="button"
                className="pill-accent-text"
                onClick={() => setShowReplyPermMenu((v) => !v)}
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: 5,
                  padding: '2px 6px 2px 2px',
                  borderRadius: 20,
                  border: 'none',
                  background: 'transparent',
                  color: 'var(--accent)',
                  fontSize: 13,
                  fontWeight: 600,
                  cursor: 'pointer',
                  fontFamily: 'inherit',
                }}
              >
                {replyPermission === 'EVERYONE' && <Globe size={14} />}
                {replyPermission === 'FOLLOWING' && <UserCheck size={14} />}
                {replyPermission === 'MUTUAL' && <Users size={14} />}
                {replyPermission === 'EVERYONE' ? 'Everyone' : replyPermission === 'FOLLOWING' ? 'Followers' : 'Mutual followers'} can reply
              </button>

              {showReplyPermMenu && (
                <div
                  style={{
                    position: 'absolute',
                    top: 'calc(100% + 6px)',
                    left: 0,
                    minWidth: 240,
                    background: 'var(--bg-card)',
                    border: '1px solid var(--border)',
                    borderRadius: 16,
                    boxShadow: '0 4px 24px rgba(0,0,0,0.22)',
                    zIndex: 60,
                    overflow: 'hidden',
                  }}
                >
                  <div style={{ padding: '14px 16px 8px', fontSize: 16, fontWeight: 700, color: 'var(--text)' }}>
                    Who can reply?
                  </div>
                  {(
                    [
                      { value: 'EVERYONE', label: 'Everyone', Icon: Globe },
                      { value: 'FOLLOWING', label: 'Followers', Icon: UserCheck },
                      { value: 'MUTUAL', label: 'Mutual followers', Icon: Users },
                    ] as const
                  ).map(({ value, label, Icon }) => (
                    <button
                      key={value}
                      type="button"
                      className="dropdown-row"
                      onClick={() => { setReplyPermission(value); setShowReplyPermMenu(false); }}
                      style={{
                        width: '100%',
                        display: 'flex',
                        alignItems: 'center',
                        gap: 12,
                        padding: '10px 16px',
                        background: replyPermission === value ? 'var(--bg-subtle)' : 'transparent',
                        border: 'none',
                        cursor: 'pointer',
                        textAlign: 'left',
                        fontFamily: 'inherit',
                      }}
                    >
                      <div style={{
                        width: 40, height: 40, borderRadius: '50%',
                        background: 'var(--accent)',
                        display: 'flex', alignItems: 'center', justifyContent: 'center',
                        flexShrink: 0,
                      }}>
                        <Icon size={20} color="#fff" />
                      </div>
                      <span style={{ flex: 1, fontSize: 15, fontWeight: 600, color: 'var(--text)' }}>{label}</span>
                      {replyPermission === value && <Check size={16} style={{ color: 'var(--accent)', flexShrink: 0 }} />}
                    </button>
                  ))}
                  <div style={{ height: 8 }} />
                </div>
              )}
            </div>
          )}

          <div style={{ height: 1, background: 'var(--border)', margin: '0 0 12px' }} />

          {isError && (
            <div
              style={{
                marginBottom: 12,
                padding: '10px 12px',
                borderRadius: 10,
                background: 'var(--coral-soft)',
                color: 'var(--coral)',
                fontSize: 13,
                lineHeight: 1.5,
              }}
            >
              {errorMessage}
            </div>
          )}

          {/* Emoji picker popover */}
          {showEmojiPicker && (
            <div
              ref={emojiPickerRef}
              style={{ position: 'relative', zIndex: 50, marginBottom: 8 }}
            >
              <EmojiPicker onEmojiClick={handleEmojiClick} lazyLoadEmojis height={360} width="100%" />
            </div>
          )}

          {/* GIF picker popover */}
          {showGifPicker && (
            <div style={{ position: 'relative', marginBottom: 8 }}>
              <GifPicker
                placement="inline"
                onSelect={(url) => void handleGifSelect(url)}
                onClose={() => setShowGifPicker(false)}
              />
            </div>
          )}

          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'space-between',
              gap: 12,
              flexWrap: 'wrap',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', gap: 4 }}>
              {/* Image upload */}
              <input
                ref={fileInputRef}
                type="file"
                accept="image/*,video/*"
                multiple
                onChange={handleFilesChange}
                style={{ display: 'none' }}
                id={inputId}
              />
              <label
                htmlFor={inputId}
                title="Add image or video"
                className="icon-knock"
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  width: 36,
                  height: 36,
                  borderRadius: 8,
                  color: compressing ? 'var(--accent)' : 'var(--text-secondary)',
                  cursor: isPending || compressing ? 'not-allowed' : 'pointer',
                  opacity: isPending || compressing ? 0.6 : 1,
                  pointerEvents: compressing ? 'none' : undefined,
                }}
              >
                {compressing ? <Loader2 size={18} style={{ animation: 'spin 1s linear infinite' }} /> : <ImagePlus size={18} />}
              </label>

              {/* GIF button */}
              <button
                type="button"
                title="Add GIF"
                className="icon-knock"
                onClick={() => { setShowGifPicker((v) => !v); setShowEmojiPicker(false); }}
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  width: 36,
                  height: 36,
                  borderRadius: 8,
                  background: 'none',
                  border: 'none',
                  color: showGifPicker ? 'var(--accent)' : 'var(--text-secondary)',
                  cursor: gifFetching ? 'not-allowed' : 'pointer',
                  opacity: gifFetching ? 0.6 : 1,
                }}
              >
                {gifFetching ? <Loader2 size={18} style={{ animation: 'spin 1s linear infinite' }} /> : <Film size={18} />}
              </button>

              {/* Emoji button */}
              <button
                type="button"
                title="Add emoji"
                className="icon-knock"
                onClick={() => { setShowEmojiPicker((v) => !v); setShowGifPicker(false); }}
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  width: 36,
                  height: 36,
                  borderRadius: 8,
                  background: 'none',
                  border: 'none',
                  color: showEmojiPicker ? 'var(--accent)' : 'var(--text-secondary)',
                  cursor: 'pointer',
                }}
              >
                <Smile size={18} />
              </button>

              {!isReply && (
                <button
                  type="button"
                  title={selectedCommunity || selectedEvent ? 'Polls are only available for posts to Everyone' : pollEnabled ? 'Poll added' : 'Add poll'}
                  className="icon-knock"
                  onClick={handleAddPoll}
                  disabled={pollEnabled || selectedCommunity !== null || selectedEvent !== null}
                  style={{
                    display: 'inline-flex',
                    alignItems: 'center',
                    justifyContent: 'center',
                    width: 36,
                    height: 36,
                    borderRadius: 8,
                    background: 'none',
                    border: 'none',
                    color: pollEnabled ? 'var(--accent)' : 'var(--text-secondary)',
                    cursor: pollEnabled || selectedCommunity !== null || selectedEvent !== null ? 'not-allowed' : 'pointer',
                    opacity: pollEnabled || selectedCommunity !== null || selectedEvent !== null ? 0.55 : 1,
                  }}
                >
                  <BarChart3 size={18} />
                </button>
              )}

              {compressing && (
                <span style={{ color: 'var(--accent)', fontSize: 13, marginLeft: 4 }}>Compressing…</span>
              )}
              {!compressing && !gifFetching && selectedFiles.length > 0 && (
                <span style={{ color: 'var(--text-tertiary)', fontSize: 13, marginLeft: 4 }}>
                  {selectedFiles.length} file{selectedFiles.length > 1 ? 's' : ''}
                </span>
              )}
              {gifFetching && (
                <span style={{ color: 'var(--accent)', fontSize: 13, marginLeft: 4 }}>Adding GIF…</span>
              )}
            </div>

            {contentLength > 0 && (
              <div style={{ display: 'inline-flex', alignItems: 'center', gap: 12, marginLeft: 'auto' }}>
                <CharCountRing count={contentLength} max={THREAD_CONTENT_MAX} />
                <div style={{ width: 1, height: 24, background: 'var(--border)' }} />
              </div>
            )}

            <button
              type="submit"
              className="btn-solid"
              disabled={!canSubmit}
              style={{
                background: 'var(--text)',
                border: 'none',
                borderRadius: 9999,
                color: 'var(--bg)',
                fontWeight: 600,
                fontSize: 14,
                padding: '9px 20px',
                cursor: canSubmit ? 'pointer' : 'not-allowed',
                opacity: canSubmit ? 1 : 0.5,
                fontFamily: 'inherit',
                display: 'inline-flex',
                alignItems: 'center',
                gap: 8,
              }}
            >
              {isPending && <LoaderCircle size={16} className="animate-spin" />}
              <span>
                {isPending
                  ? isReply ? 'Replying...' : 'Posting...'
                  : isReply ? 'Reply' : 'Post'}
              </span>
            </button>
          </div>
        </div>
      </div>
    </form>
  );
}
