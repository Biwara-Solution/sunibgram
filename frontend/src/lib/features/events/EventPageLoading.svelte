<div role="status" aria-label="Loading event">
  <div class="event-head">
    <span class="bone" style:width="240px" style:height="28px"></span>
    <span class="bone" style:width="160px" style:height="14px" style:margin-top="10px"></span>
  </div>
  {#each [150, 190] as width (width)}
    <div class="event-fact">
      <span class="bone" style:width="20px" style:height="20px"></span>
      <p>
        <span class="bone" style:width="{width}px" style:height="14px"></span>
        <span class="bone" style:width="90px" style:height="12px" style:margin-top="8px"></span>
      </p>
    </div>
  {/each}
</div>
