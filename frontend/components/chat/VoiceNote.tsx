'use client';

import { useRef, useState } from 'react';

export const minutes = (seconds: number) =>
  `${Math.floor(seconds / 60)}:${String(Math.floor(seconds % 60)).padStart(2, '0')}`;

export function VoiceNote({ url }: { url: string }) {
  const audio = useRef<HTMLAudioElement>(null);
  const [playing, setPlaying] = useState(false);
  const [at, setAt] = useState(0);
  const [length, setLength] = useState(0);
  const [failed, setFailed] = useState(false);

  const toggle = () => {
    const player = audio.current!;
    if (playing) return player.pause();
    if (failed) player.load();
    setFailed(false);
    player.play().catch(() => setFailed(true));
  };

  return (
    <div className="voice-note">
      <audio
        ref={audio}
        src={url}
        preload="metadata"
        onPlay={() => setPlaying(true)}
        onPause={() => setPlaying(false)}
        onEnded={() => setAt(0)}
        onError={() => setFailed(true)}
        onDurationChange={({ currentTarget: player }) => {
          if (Number.isFinite(player.duration)) {
            setLength(player.duration);
            if (player.currentTime > player.duration - 0.01) player.currentTime = 0;
          } else {
            // A recording from the browser does not say how long it is. Going past the end finds out.
            player.currentTime = 1e7;
          }
        }}
        onTimeUpdate={({ currentTarget: player }) => {
          if (Number.isFinite(player.duration)) setAt(player.currentTime);
        }}
      />
      <button type="button" onClick={toggle}>
        {playing ? 'Pause' : 'Play'}
      </button>
      {failed ? (
        <span role="alert">Couldn&apos;t play this.</span>
      ) : (
        <>
          <input
            type="range"
            aria-label="Position"
            min={0}
            max={length || 1}
            step={0.1}
            value={at}
            aria-valuetext={`${minutes(at)} of ${minutes(length)}`}
            onChange={(e) => {
              audio.current!.currentTime = Number(e.target.value);
              setAt(Number(e.target.value));
            }}
          />
          <span>{minutes(playing || at > 0 ? at : length)}</span>
        </>
      )}
    </div>
  );
}
