<script lang="ts">
  let clouds = $state<HTMLDivElement>();
  let near = $state<HTMLSpanElement>();

  /** One cloud follows the mouse. The time it needs is in the styles. */
  function follow({ clientX, clientY, pointerType }: PointerEvent) {
    if (pointerType !== 'mouse' || !clouds || !near) return;
    const { left, top, width, height } = clouds.getBoundingClientRect();
    near.style.transform = `translate(${clientX - left - width / 2}px, ${clientY - top - height / 2}px)`;
  }
</script>

<svelte:window onpointermove={follow} />

<!-- The colours that move behind the text of a banner -->
<div bind:this={clouds} class="about-clouds" aria-hidden="true">
  <span></span><span></span><span></span><span bind:this={near}></span>
</div>
