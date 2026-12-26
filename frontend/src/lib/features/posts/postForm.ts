export interface ThreadPollOptionInput {
  label: string;
  image?: File | null;
}

export interface ThreadPollInput {
  question?: string;
  options: ThreadPollOptionInput[];
  durationSeconds: number;
}

export interface GifInPost {
  url: string;
  width: number;
  height: number;
  place: number;
}

export interface ThreadMutationParams {
  content: string;
  files?: File[];
  gifs?: GifInPost[];
  parentId?: number | string;
  quoteId?: number;
  keepMediaIds?: number[];
  isPrivate?: boolean;
  poll?: ThreadPollInput;
  replyPermission?: string;
  eventId?: string;
  /** Up for 24 hours, then only in the author's archive. */
  day?: boolean;
}

export function buildThreadFormData(params: ThreadMutationParams): FormData {
  const formData = new FormData();
  formData.append('content', params.content);
  if (params.parentId !== undefined) {
    formData.append('parent_id', String(params.parentId));
  }
  if (params.quoteId !== undefined) {
    formData.append('quote_id', String(params.quoteId));
  }
  if (params.keepMediaIds !== undefined) {
    formData.append('keep_media_ids', params.keepMediaIds.join(','));
  }
  if (params.isPrivate !== undefined) {
    formData.append('is_private', String(params.isPrivate));
  }
  if (params.replyPermission && !params.parentId) {
    formData.append('reply_permission', params.replyPermission);
  }
  if (params.eventId !== undefined) {
    formData.append('event_id', params.eventId);
  }
  if (params.day) formData.append('day', 'true');
  params.files?.forEach((file) => {
    formData.append('files', file);
  });
  if (params.gifs?.length) formData.append('gifs', JSON.stringify(params.gifs));
  if (params.poll) {
    formData.append('poll_question', params.poll.question?.trim() ?? '');
    formData.append('poll_duration_seconds', String(params.poll.durationSeconds));
    params.poll.options.forEach((option) => {
      formData.append('poll_options', option.label);
    });
    const optionImages = params.poll.options.map((option) => option.image).filter((image): image is File => image instanceof File);
    if (optionImages.length === params.poll.options.length) {
      optionImages.forEach((image) => {
        formData.append('poll_option_images', image);
      });
    }
  }
  return formData;
}
