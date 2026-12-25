<script lang="ts">
  import { onMount } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import type { Language } from '#lib/features/about/language/language.ts';
  import { site as en } from '#lib/features/about/texts/en/site.ts';
  import { site as id } from '#lib/features/about/texts/id/site.ts';
  import { FRAME } from './frame.ts';
  import type { FromFrame, SceneName, ToFrame } from './scenes.ts';

  interface DemoProps {
    language: Language;
    /** What the frame shows, for people who do not see it. */
    label: string;
    /** They play one after the other, then from the start again. */
    scenes: SceneName[];
    /** Takes all the width there is, and shows the app like on a computer. */
    isWide?: boolean;
  }
  /** The real app in a frame, playing by itself. Nothing inside can be pressed. */
  let { language, label, scenes, isWide = false }: DemoProps = $props();
  const t = $derived({ en, id }[language].demo);
  let box: HTMLElement;
  let frame = $state<HTMLIFrameElement>();
  let width = $state(0);
  const calm = new MediaQuery('(prefers-reduced-motion: reduce)', false);
  let isReady = $state(false);
  let isLate = $state(false);
  let isClose = $state(false);
  let isSeen = $state(false);
  let isHidden = $state(false);
  const plays = $derived(isReady && isSeen && !isHidden && !calm.current);

  /** The app needs 1100 px for its columns, and a little less room is no reason to leave them out. */
  const DESK = 1120;
  /** The width of a normal phone. In less than that the app cuts names. */
  const PHONE = 380;
  const onlyWide = $derived(scenes.length === 1 && scenes[0] === 'columns');
  const zoom = $derived.by(() => {
    if (width && width < PHONE) return width / PHONE;
    if (!isWide || !width) return 1;
    if (onlyWide) return Math.max(0.6, Math.min(1, width / DESK));
    return width < 860 ? 1 : Math.min(1, width / DESK);
  });

  const tell = (what: ToFrame) => frame?.contentWindow?.postMessage(what, location.origin);
  const tellTheme = () => tell({ theme: document.documentElement.dataset.theme === 'black' ? 'black' : 'white' });
  $effect(() => {
    if (isReady) tell({ play: plays });
  });

  // Each frame is a whole app, so only the ones near the screen are there.
  $effect(() => {
    if (!isClose) return;
    const late = setTimeout(() => (isLate = true), 10_000);
    return () => {
      clearTimeout(late);
      isLate = false;
      isReady = false;
    };
  });

  onMount(() => {
    const listen = ({ source, data }: MessageEvent<FromFrame>) => {
      if (!frame || source !== frame.contentWindow || data.demo !== 'ready') return;
      tellTheme();
      tell({ start: { scenes: $state.snapshot(scenes), language } });
      isReady = true;
    };
    window.addEventListener('message', listen);
    const look = new MutationObserver(tellTheme);
    look.observe(document.documentElement, { attributeFilter: ['data-theme'] });
    const close = new IntersectionObserver(([entry]) => (isClose = entry.isIntersecting), { rootMargin: '700px 0px' });
    const seen = new IntersectionObserver(([entry]) => (isSeen = entry.isIntersecting), { threshold: 0.4 });
    close.observe(box);
    seen.observe(box);
    return () => {
      window.removeEventListener('message', listen);
      look.disconnect();
      close.disconnect();
      seen.disconnect();
    };
  });
</script>

<svelte:document onvisibilitychange={() => (isHidden = document.hidden)} />

<figure class={['demo', isWide && 'is-wide']} aria-label={label}>
  <div bind:this={box} bind:clientWidth={width} class="demo-app" style:--zoom={zoom}>
    {#if !isReady}
      <p class="demo-wait" role="status">{isLate ? t.failed : t.loading}</p>
    {/if}
    {#if isClose}
      {#key language}
        <iframe bind:this={frame} src={FRAME} title={label} width="478" height="600" inert tabindex="-1"></iframe>
      {/key}
    {/if}
  </div>
</figure>
