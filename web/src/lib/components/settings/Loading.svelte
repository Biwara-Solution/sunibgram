<script lang="ts">
</script>

<div role="status" aria-label="Loading archive">
  {#each ['80%', '55%', '70%'] as width (width)}
    <div class="archive-row">
      <div>
        <span class="bone" style:display="block" style:width style:height="14px"></span>
        <span class="bone" style:display="block" style:width="40%" style:height="12px" style:margin-top="9px"></span>
      </div>
      <span class="bone" style:width="76px" style:height="34px" style:margin-right="12px"></span>
    </div>
  {/each}
</div>
