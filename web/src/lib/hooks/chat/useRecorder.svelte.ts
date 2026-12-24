import { onMount } from 'svelte';

const TYPES = ['audio/webm;codecs=opus', 'audio/webm', 'audio/mp4', 'audio/ogg;codecs=opus'];

export const canRecord = () => typeof MediaRecorder !== 'undefined' && !!navigator.mediaDevices;

function release(recorder: MediaRecorder | null) {
  recorder?.stream.getTracks().forEach((track) => track.stop());
}

/** Records one voice note. seconds is null while nothing is recorded. */
export function useRecorder(onError: (text: string) => void) {
  let recorder: MediaRecorder | null = null;
  let parts: Blob[] = [];
  let asking = $state(false);
  let seconds = $state<number | null>(null);
  let gone = false;
  $effect(() => {
    if (seconds === null) return;
    const timer = setTimeout(() => (seconds = seconds! + 1), 1000);
    return () => clearTimeout(timer);
  });
  // Leaving the conversation turns the microphone off.
  onMount(() => {
    gone = false;
    return () => {
      gone = true;
      release(recorder);
    };
  });
  const start = async () => {
    asking = true;
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const next = new MediaRecorder(stream, { mimeType: TYPES.find((type) => MediaRecorder.isTypeSupported(type)) });
      if (gone) return release(next);
      parts = [];
      next.ondataavailable = ({ data }) => data.size > 0 && parts.push(data);
      next.start();
      recorder = next;
      seconds = 0;
    } catch (error) {
      const refused = error instanceof DOMException && error.name === 'NotAllowedError';
      onError(refused ? 'Allow the microphone in your browser first.' : "Couldn't find a microphone.");
    } finally {
      asking = false;
    }
  };
  /** Ends the recording. onFile gets the voice note, or leave it out to throw it away. */
  const stop = (onFile?: (file: File) => void) => {
    const current = recorder;
    recorder = null;
    seconds = null;
    if (!current) return;
    current.onstop = () => {
      release(current);
      const type = current.mimeType || 'audio/webm';
      const end = type.includes('mp4') ? 'm4a' : type.includes('ogg') ? 'ogg' : 'webm';
      if (parts.length > 0) onFile?.(new File(parts, `voice-note.${end}`, { type }));
    };
    current.stop();
  };
  return {
    get seconds() {
      return seconds;
    },
    get asking() {
      return asking;
    },
    start,
    stop,
  };
}
