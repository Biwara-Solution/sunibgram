<div role="status" aria-label="Loading">
  {#each [0, 1, 2] as i (i)}
    <div class="chat-row">
      <span class="bone" style:width="44px" style:height="44px" style:border-radius="50%"></span>
      <span class="chat-row-text" style:display="grid" style:gap="8px">
        <span class="bone" style:width="40%" style:height="12px"></span>
        <span class="bone" style:width="72%" style:height="12px"></span>
      </span>
    </div>
  {/each}
</div>
