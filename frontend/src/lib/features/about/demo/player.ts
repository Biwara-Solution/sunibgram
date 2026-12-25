import { goto } from '$app/navigation';
import { page } from '$app/state';
import type { QueryClient } from '@tanstack/svelte-query';
import { toast } from 'svelte-sonner';
import { columns } from '#lib/features/columns/columns.svelte.ts';
import { compose } from '#lib/features/posts/create-post/compose.svelte.ts';
import { FRAME } from './frame.ts';
import { Hand } from './hand.ts';
import { PLAYS } from './play.ts';
import { setLanguage } from './samplePeople.ts';
import { setTheme } from './sampleServer.ts';
import { resetSamples } from './sampleState.ts';
import { SCENES, type FromFrame, type SceneName, type ToFrame } from './scenes.ts';

let isStarted = false;

/** Uses the real app like a person would, inside the frame of a demo. The page around the frame says what to play. */
export function startPlayer(client: QueryClient) {
  // The player comes back to its empty page before every round.
  if (isStarted || window.parent === window) return;
  isStarted = true;
  const pointer = document.createElement('div');
  pointer.className = 'demo-pointer';
  pointer.ariaHidden = 'true';
  document.body.append(pointer);
  const hand = new Hand(pointer);

  /** Everything as it was before the first round, on the page where this scene begins. */
  const startFresh = async (scene: SceneName) => {
    hand.rest();
    compose.close();
    toast.dismiss();
    await goto(FRAME, { replace: true });
    client.clear();
    resetSamples();
    columns.change(() => [{ kind: 'for-you' }, { kind: 'following' }, { kind: 'activity' }]);
    await goto(SCENES[scene], { replace: true });
  };

  const playAll = async (scenes: SceneName[]) => {
    for (let at = 0, isFirst = true; ; at = (at + 1) % scenes.length) {
      isFirst ||= at === 0;
      try {
        if (isFirst) await startFresh(scenes[at]);
        await PLAYS[scenes[at]](hand, isFirst);
        isFirst = false;
      } catch (error) {
        // Nobody can start the demo again by hand, so it goes on with the next scene.
        console.warn(`Demo, ${scenes[at]}:`, error);
        isFirst = true;
        await hand.wait(1000);
      }
    }
  };

  // The real one would move the page around the frame.
  history.back = () => void goto(page.url.pathname === '/messages' ? '/messages' : '/');
  window.addEventListener('message', ({ source, origin, data }: MessageEvent<ToFrame>) => {
    if (source !== window.parent || origin !== location.origin) return;
    if (data.theme) setTheme(data.theme);
    if (data.start) {
      setLanguage(data.start.language);
      void playAll(data.start.scenes);
    }
    if (data.play !== undefined) hand.playing = data.play;
  });
  window.parent.postMessage({ demo: 'ready' } satisfies FromFrame, location.origin);
}
