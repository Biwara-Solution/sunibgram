<div role="status" aria-label="Loading people" class="people">
  {#each [130, 170, 110, 150, 120] as width (width)}
    <div class="person-row">
      <span class="bone" style:width="36px" style:height="36px" style:border-radius="50%"></span>
      <span class="bone" style:width={`${width}px`} style:height="14px"></span>
    </div>
  {/each}
</div>
