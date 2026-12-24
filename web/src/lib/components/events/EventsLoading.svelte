<div role="status" aria-label="Loading events">
  {#each [0, 1, 2, 3] as i (i)}
    <div class="event-item">
      <div class="event-row is-full">
        <span class="bone" style:flex="none" style:width="56px" style:height="60px" style:border-radius="10px"></span>
        <span style:flex="1">
          <span class="bone" style:width="60%" style:height="14px"></span>
          <span class="bone" style:width="78%" style:height="12px" style:margin-top="10px"></span>
        </span>
      </div>
    </div>
  {/each}
</div>
