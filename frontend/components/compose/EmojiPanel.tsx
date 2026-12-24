'use client';

import dynamic from 'next/dynamic';
// Types only: a value import would put the whole picker into the first load of every page.
import type { EmojiStyle, Theme } from 'emoji-picker-react';
import { useState } from 'react';
import { GifPicker, hasGifs } from '@/components/chat/GifPicker';

const EmojiPicker = dynamic(() => import('emoji-picker-react'), {
  ssr: false,
  loading: () => <div className="bone" style={{ height: 320 }} />,
});

interface EmojiPanelProps {
  onEmoji: (emoji: string) => void;
  onGif?: (url: string) => void;
}

/** Emoji and GIFs in one panel. */
export function EmojiPanel({ onEmoji, onGif }: EmojiPanelProps) {
  const [showGifs, setShowGifs] = useState(false);
  return (
    <div className="emoji-panel">
      {onGif && hasGifs && (
        <div className="tabs is-small">
          <button type="button" aria-pressed={!showGifs} onClick={() => setShowGifs(false)}>
            Emoji
          </button>
          <button type="button" aria-pressed={showGifs} onClick={() => setShowGifs(true)}>
            GIF
          </button>
        </div>
      )}
      {showGifs && onGif ? (
        <GifPicker onSelect={onGif} />
      ) : (
        <EmojiPicker
          width="100%"
          height={320}
          lazyLoadEmojis
          // The device's own emoji. The other styles load a picture from another company for each one.
          emojiStyle={'native' as EmojiStyle}
          theme={(document.documentElement.dataset.theme === 'white' ? 'light' : 'dark') as Theme}
          previewConfig={{ showPreview: false }}
          onEmojiClick={({ emoji }) => onEmoji(emoji)}
        />
      )}
    </div>
  );
}
