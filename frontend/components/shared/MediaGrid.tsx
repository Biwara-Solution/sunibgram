import Link from 'next/link';
import { Images, Play } from '@/components/ui/icons';
import { photoSizes } from '@/lib/photo';

export interface MediaThreadItem {
  id: number;
  media: { url: string }[];
}

const isVideo = (url: string) => /\.(mp4|webm|mov|ogg)$/i.test(url.split('?')[0]);

/** The first photo or video of each post. A tap opens the post. */
export function MediaGrid({ threads }: { threads: MediaThreadItem[] }) {
  return (
    <ul className="media-grid">
      {threads.map(({ id, media }) => {
        const video = isVideo(media[0].url);
        return (
          <li key={id}>
            <Link href={`/thread/${id}`} prefetch={false} aria-label={`Open post with ${media.length > 1 ? `${media.length} photos or videos` : video ? 'a video' : 'a photo'}`}>
              {video ? (
                <video src={media[0].url} muted playsInline preload="metadata" />
              ) : (
                // eslint-disable-next-line @next/next/no-img-element
                <img
                  src={media[0].url}
                  srcSet={photoSizes(media[0].url)}
                  sizes="(max-width: 639px) 33vw, 206px"
                  alt=""
                  width={206}
                  height={206}
                  loading="lazy"
                />
              )}
              {(video || media.length > 1) && (
                <span className="media-grid-mark">{video ? <Play size={16} /> : <Images size={16} />}</span>
              )}
            </Link>
          </li>
        );
      })}
    </ul>
  );
}
