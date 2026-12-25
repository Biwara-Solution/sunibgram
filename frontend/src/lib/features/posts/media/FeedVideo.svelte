<script lang="ts">
  import { onMount } from 'svelte';

  /** Plays without sound while most of it is in view. */
  let { url }: { url: string } = $props();
  let ref = $state<HTMLVideoElement>();
  onMount(() => {
    const video = ref;
    if (!video || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    const observer = new IntersectionObserver(
      ([entry]) => {
        if (!entry.isIntersecting) return video.pause();
        // One at a time: the last one that came into view plays.
        document
          .querySelectorAll<HTMLVideoElement>('video[data-feed]')
          .forEach((other) => other !== video && other.pause());
        video.play().catch(() => {});
      },
      { threshold: 0.6 },
    );
    observer.observe(video);
    return () => observer.disconnect();
  });
</script>

<video bind:this={ref} data-feed src={url} muted loop playsinline controls preload="metadata"></video>
