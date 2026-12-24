'use client';

import { useEffect, useRef, useState } from 'react';

const TYPES = ['audio/webm;codecs=opus', 'audio/webm', 'audio/mp4', 'audio/ogg;codecs=opus'];

export const canRecord = () => typeof MediaRecorder !== 'undefined' && !!navigator.mediaDevices;

function release(recorder: MediaRecorder | null) {
  recorder?.stream.getTracks().forEach((track) => track.stop());
}

/** Records one voice note. seconds is null while nothing is recorded. */
export function useRecorder(onError: (text: string) => void) {
  const recorder = useRef<MediaRecorder | null>(null);
  const parts = useRef<Blob[]>([]);
  const [asking, setAsking] = useState(false);
  const [seconds, setSeconds] = useState<number | null>(null);
  const gone = useRef(false);

  useEffect(() => {
    if (seconds === null) return;
    const timer = setTimeout(() => setSeconds(seconds + 1), 1000);
    return () => clearTimeout(timer);
  }, [seconds]);

  // Leaving the conversation turns the microphone off.
  useEffect(() => {
    gone.current = false;
    return () => {
      gone.current = true;
      release(recorder.current);
    };
  }, []);

  const start = async () => {
    setAsking(true);
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const next = new MediaRecorder(stream, { mimeType: TYPES.find((type) => MediaRecorder.isTypeSupported(type)) });
      if (gone.current) return release(next);
      parts.current = [];
      next.ondataavailable = ({ data }) => data.size > 0 && parts.current.push(data);
      next.start();
      recorder.current = next;
      setSeconds(0);
    } catch (error) {
      const refused = error instanceof DOMException && error.name === 'NotAllowedError';
      onError(refused ? 'Allow the microphone in your browser first.' : "Couldn't find a microphone.");
    } finally {
      setAsking(false);
    }
  };

  /** Ends the recording. onFile gets the voice note, or leave it out to throw it away. */
  const stop = (onFile?: (file: File) => void) => {
    const current = recorder.current;
    recorder.current = null;
    setSeconds(null);
    if (!current) return;
    current.onstop = () => {
      release(current);
      const type = current.mimeType || 'audio/webm';
      const end = type.includes('mp4') ? 'm4a' : type.includes('ogg') ? 'ogg' : 'webm';
      if (parts.current.length > 0) onFile?.(new File(parts.current, `voice-note.${end}`, { type }));
    };
    current.stop();
  };

  return { seconds, asking, start, stop };
}
