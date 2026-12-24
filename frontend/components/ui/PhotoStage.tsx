'use client';

import { useState, type ReactNode } from 'react';
import { ChevronLeft, ChevronRight, X } from './icons';

export interface StagePhoto {
  url: string;
  alt: string;
  width?: number;
  height?: number;
}

interface PhotoStageProps {
  photos: StagePhoto[];
  start: number;
  onClose: () => void;
  children?: ReactNode;
}

/** The black part of a photo viewer. It belongs in a DialogShell with the class "viewer". */
export function PhotoStage({ photos, start, onClose, children }: PhotoStageProps) {
  const [at, setAt] = useState(start);
  const { url, alt, width, height } = photos[at];
  const go = (step: number) => setAt((i) => Math.min(photos.length - 1, Math.max(0, i + step)));
  return (
    <div
      className="viewer-stage"
      onKeyDown={(e) => {
        if (e.key === 'ArrowLeft') go(-1);
        if (e.key === 'ArrowRight') go(1);
      }}
    >
      <button type="button" className="icon-button viewer-close" aria-label="Close" onClick={onClose}>
        <X size={24} />
      </button>
      {/* eslint-disable-next-line @next/next/no-img-element */}
      <img key={url} src={url} alt={alt} width={width || undefined} height={height || undefined} />
      {/* Both stay at the ends, so the pressed one keeps the keyboard focus and the arrow keys go on working. */}
      {photos.length > 1 && (
        <>
          <button type="button" className="icon-button viewer-prev" aria-label="Previous photo" aria-disabled={at === 0} onClick={() => go(-1)}>
            <ChevronLeft size={24} />
          </button>
          <button type="button" className="icon-button viewer-next" aria-label="Next photo" aria-disabled={at === photos.length - 1} onClick={() => go(1)}>
            <ChevronRight size={24} />
          </button>
        </>
      )}
      {children}
    </div>
  );
}
