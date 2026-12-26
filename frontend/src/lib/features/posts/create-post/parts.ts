import { compressImage, UNREADABLE } from '#lib/platform/photos/compressImage.ts';
import { THREAD_CONTENT_MAX } from '#lib/features/posts/post.ts';
import type { GifInPost } from '#lib/features/posts/postForm.ts';

export const MAX_FILES = 4;

const POST_MB = 5;

const FILE_TYPES = /\.(jpe?g|png|webp|gif|mp4|mov)$/i;

export interface Attachment {
  id: string;
  file: File;
  url: string;
  isVideo: boolean;
  /** Why this file cannot be sent. */
  problem?: string;
}

/** What a post shows: a file, or a GIF that stays at KLIPY and has only an address. */
export type PartFile = Omit<Attachment, 'file'> & { file?: File; width?: number; height?: number };

export interface PollChoice {
  id: string;
  label: string;
  image?: File;
  imageUrl?: string;
  /** The photo is still being made smaller. */
  preparing?: boolean;
}

export interface PollDraft {
  choices: PollChoice[];
  hours: number;
}

/** One post in the window. Several of them become one thread. */
export interface Part {
  id: string;
  text: string;
  files: PartFile[];
  poll?: PollDraft;
  /** Files still being made ready. */
  preparing?: number;
}

export type ChangePart = (change: (part: Part) => Part) => void;

let lastId = 0;

export const newId = () => `p${++lastId}`;

export const newPart = (text = ''): Part => ({ id: newId(), text, files: [] });

export const newChoice = (label = ''): PollChoice => ({ id: newId(), label });

/** Negative when the text is too long. The server counts the same way. */
export const charsLeft = (text: string) => THREAD_CONTENT_MAX - [...text.trim()].length;

export const hasContent = ({ text, files, poll, preparing }: Part) =>
  !!text.trim() || files.length > 0 || !!preparing || !!poll?.choices.some((c) => c.label.trim());

export function pollProblem(poll: PollDraft): string | undefined {
  if (poll.choices.some((c) => !c.label.trim())) return 'Fill in every choice.';
  if (poll.choices.some((c) => c.preparing)) return 'Preparing photos';
  if (poll.choices.some((c) => c.image) && !poll.choices.every((c) => c.image)) {
    return 'Add a photo to every choice, or to none.';
  }
}

export const canSend = (part: Part) =>
  !part.preparing &&
  charsLeft(part.text) >= 0 &&
  (part.poll ? !pollProblem(part.poll) : !!part.text.trim() || part.files.some((f) => !f.problem)) &&
  !part.files.some((f) => f.problem);

/** Makes photos smaller first, and says which files the server would refuse. */
export async function prepareFiles(files: File[], maxMb = POST_MB): Promise<Attachment[]> {
  return Promise.all(
    files.map(async (original) => {
      let unreadable = false;
      const file = await compressImage(original).catch((error: Error) => {
        unreadable = error.message === UNREADABLE;
        return original;
      });
      const problem = !FILE_TYPES.test(file.name)
        ? 'This kind of file does not work here.'
        : file.size > maxMb * 1024 * 1024
          ? `Too big. The limit is ${maxMb} MB.`
          : unreadable
            ? UNREADABLE
            : undefined;
      return { id: newId(), file, url: URL.createObjectURL(file), isVideo: file.type.startsWith('video/'), problem };
    }),
  );
}

export const gifFile = (url: string, width = 0, height = 0): PartFile => ({
  id: newId(),
  url,
  width,
  height,
  isVideo: false,
});

/** What the server gets: files to store, and the addresses of GIFs with their place between them. */
export function toSend(all: PartFile[]): { files: File[]; gifs: GifInPost[] } {
  return {
    files: all.flatMap((f) => f.file ?? []),
    gifs: all.flatMap(({ file, url, width = 0, height = 0 }, place) => (file ? [] : { url, width, height, place })),
  };
}

/** Previews stay in memory until they are given back. */
export function forgetPreviews(part: Part) {
  part.files.forEach((f) => URL.revokeObjectURL(f.url));
  part.poll?.choices.forEach((c) => c.imageUrl && URL.revokeObjectURL(c.imageUrl));
}
