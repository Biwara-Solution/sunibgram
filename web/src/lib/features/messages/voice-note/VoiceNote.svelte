<script lang="ts">
  import { minutes } from './voiceNote.ts';

  let { url }: { url: string } = $props();
  let audio = $state<HTMLAudioElement>();
  let playing = $state(false);
  let at = $state(0);
  let length = $state(0);
  let failed = $state(false);
  const toggle = () => {
    const player = audio!;
    if (playing) return player.pause();
    if (failed) player.load();
    failed = false;
    player.play().catch(() => (failed = true));
  };
</script>

<div class="voice-note">
  <audio
    bind:this={audio}
    src={url}
    preload="metadata"
    onplay={() => (playing = true)}
    onpause={() => (playing = false)}
    onended={() => (at = 0)}
    onerror={() => (failed = true)}
    ondurationchange={({ currentTarget: player }) => {
      if (Number.isFinite(player.duration)) {
        length = player.duration;
        if (player.currentTime > player.duration - 0.01) player.currentTime = 0;
      } else {
        // A recording from the browser does not say how long it is. Going past the end finds out.
        player.currentTime = 1e7;
      }
    }}
    ontimeupdate={({ currentTarget: player }) => {
      if (Number.isFinite(player.duration)) at = player.currentTime;
    }}
  ></audio>
  <button type="button" onclick={toggle}>
    {playing ? 'Pause' : 'Play'}
  </button>
  {#if failed}
    <span role="alert">Couldn't play this.</span>
  {:else}
    <input
      type="range"
      aria-label="Position"
      min={0}
      max={length || 1}
      step={0.1}
      value={at}
      aria-valuetext={`${minutes(at)} of ${minutes(length)}`}
      oninput={(e) => {
        audio!.currentTime = Number(e.currentTarget.value);
        at = Number(e.currentTarget.value);
      }}
    />
    <span>{minutes(playing || at > 0 ? at : length)}</span>
  {/if}
</div>
