import type { CSSProperties } from 'react';
import { AvatarFallback, AvatarImage, AvatarRoot } from '@/components/ui/avatar';
import { smallPhoto } from '@/lib/photo';

const SIZE_MAP = { sm: 32, md: 40, lg: 84 } as const;
// Dark enough for white letters in both themes. The first letter picks the shade, so a person keeps theirs.
const SHADES = ['#3f4a5a', '#5a4a3f', '#46553f', '#57435a', '#3f5557', '#4d4d56', '#5b4248', '#41506a', '#54513c'];

interface AvatarProps {
  username: string;
  avatarUrl?: string | null;
  size?: keyof typeof SIZE_MAP | number;
  className?: string;
  style?: CSSProperties;
}

/** Decorative: the name always stands next to it. */
export function Avatar({ username, avatarUrl, size = 'md', className, style }: AvatarProps) {
  const px = typeof size === 'number' ? size : SIZE_MAP[size];
  const parts = username.split(/[\s._-]+/).filter(Boolean);
  const initials = (parts.length > 1 ? parts[0][0] + parts[1][0] : username.slice(0, 1)).toUpperCase();

  return (
    <AvatarRoot aria-hidden="true" className={className} style={{ width: px, height: px, ...style }}>
      {avatarUrl?.trim() && <AvatarImage src={smallPhoto(avatarUrl, px)} alt="" width={px} height={px} />}
      <AvatarFallback
        style={{
          background: SHADES[(username.charCodeAt(0) || 0) % SHADES.length],
          color: '#fff',
          fontSize: Math.max(11, Math.round(px * 0.36)),
          fontWeight: 600,
        }}
      >
        {initials}
      </AvatarFallback>
    </AvatarRoot>
  );
}
