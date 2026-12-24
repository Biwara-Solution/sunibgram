'use client';

import { useEffect, useRef, useState } from 'react';
import { ImageCropModal } from '@/components/profile/ImageCropModal';
import { ImageIcon } from '@/components/ui/icons';
import { IMAGE_MAX_BYTES } from '@/lib/compressImage';

/** Undefined as long as the saved picture stays. */
export type NewBanner = { file: File; url: string } | 'removed' | undefined;

interface BannerFieldProps {
  what: 'banner' | 'poster';
  /** The address of the picture that is saved already. */
  saved?: string;
  value: NewBanner;
  onChange: (value: NewBanner) => void;
}

/** The wide picture on top of a community or an event: choose, crop, change, remove. */
export function BannerField({ what, saved, value, onChange }: BannerFieldProps) {
  const file = useRef<HTMLInputElement>(null);
  const [crop, setCrop] = useState<{ src: string; name: string }>();
  const url = value === 'removed' ? undefined : value?.url ?? saved;

  useEffect(() => {
    if (value && value !== 'removed') return () => URL.revokeObjectURL(value.url);
  }, [value]);
  useEffect(() => {
    if (crop) return () => URL.revokeObjectURL(crop.src);
  }, [crop]);

  return (
    <div className="banner-field">
      {/* eslint-disable-next-line @next/next/no-img-element */}
      {url && <img src={url} alt={what === 'banner' ? 'Banner' : 'Poster'} width={440} height={104} />}
      <div>
        <button type="button" className={url ? 'button is-small' : 'button is-plain'} onClick={() => file.current?.click()}>
          <ImageIcon size={20} />
          {url ? `Change ${what}` : `Choose a ${what}`}
        </button>
        {url && (
          <button type="button" className="button is-small" onClick={() => onChange(saved ? 'removed' : undefined)}>
            Remove
          </button>
        )}
      </div>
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
          aspect={3}
          maxSizeBytes={IMAGE_MAX_BYTES.banner}
          onComplete={(cropped, preview) => {
            onChange({ file: cropped, url: preview });
            setCrop(undefined);
          }}
          onClose={() => setCrop(undefined)}
        />
      )}
    </div>
  );
}
