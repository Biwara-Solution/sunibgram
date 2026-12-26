<script lang="ts">
  /** The shape of a post that is still loading. It has the size of a real one, so nothing jumps. */
  let { photo }: { photo?: boolean } = $props();
</script>

<div class="post-loading">
  <span class="bone" style:flex="none" style:width="36px" style:height="36px" style:border-radius="50%"></span>
  <div style:display="flex" style:flex="1" style:flex-direction="column" style:gap="9px" style:padding-top="4px">
    <span class="bone" style:width="34%" style:height="12px"></span>
    <span class="bone" style:width="92%" style:height="12px"></span>
    <span class="bone" style:width="64%" style:height="12px"></span>
    {#if photo}
      <span class="bone" style:height="260px" style:border-radius="8px"></span>
    {/if}
  </div>
</div>
