'use client';

import dynamic from 'next/dynamic';
import { useEffect, useRef, useState } from 'react';
import { Avatar } from '@/components/shared/Avatar';

const ImageCropModal = dynamic(() => import('./ImageCropModal').then((m) => m.ImageCropModal), { ssr: false });

export interface PickedPhoto {
  file: File;
  url: string;
}

interface PhotoFieldProps {
  username: string;
  url?: string | null;
  onPick: (photo: PickedPhoto) => void;
  onRemove: () => void;
}

/** The profile photo: choose one, cut it to a square, or take it away. */
export function PhotoField({ username, url, onPick, onRemove }: PhotoFieldProps) {
  const file = useRef<HTMLInputElement>(null);
  const [crop, setCrop] = useState<{ src: string; name: string }>();

  useEffect(() => {
    if (crop) return () => URL.revokeObjectURL(crop.src);
  }, [crop]);

  return (
    <div className="edit-photo">
      <Avatar username={username} avatarUrl={url} size={64} />
      <button type="button" className="button is-small" onClick={() => file.current?.click()}>
        {url ? 'Change photo' : 'Add a photo'}
      </button>
      {url && (
        <button type="button" className="button is-small is-plain" onClick={onRemove}>
          Remove
        </button>
      )}
      <input
        ref={file}
        type="file"
        hidden
        accept="image/jpeg,image/png,image/webp"
        onChange={(e) => {
          const picked = e.target.files?.[0];
          e.target.value = '';
          if (picked) setCrop({ src: URL.createObjectURL(picked), name: picked.name });
        }}
      />
      {crop && (
        <ImageCropModal
          imageSrc={crop.src}
          filename={crop.name}
          aspect={1}
          onComplete={(cropped, preview) => {
            onPick({ file: cropped, url: preview });
            setCrop(undefined);
          }}
          onClose={() => setCrop(undefined)}
        />
      )}
    </div>
  );
}
