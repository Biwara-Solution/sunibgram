<script lang="ts" module>
  // What one account opens, with the names that the app uses.
  const PARTS: [name: string, x: number, y: number][] = [
    ['Activity', 146, 72],
    ['Communities', 322, 108],
    ['For you', 82, 172],
    ['Messages', 236, 200],
    ['Columns', 412, 222],
    ['Events', 322, 304],
    ['Saved', 122, 312],
    ['Insights', 236, 392],
  ];

  /** Dots spread evenly over a ball, and of those the ones on the near side. */
  const DOTS = Array.from({ length: 1100 }, (_, i) => {
    const y = 1 - (i / 1099) * 2;
    const ring = Math.sqrt(1 - y * y);
    const turn = i * Math.PI * (3 - Math.sqrt(5));
    return Math.sin(turn) * ring > 0.02 && `M${Math.round(250 + Math.cos(turn) * ring * 232)} ${Math.round(236 - y * 232)}h0`;
  })
    .filter(Boolean)
    .join('');
</script>

<div class="about-globe">
  <svg viewBox="0 0 500 472" aria-hidden="true"><path d={DOTS} /></svg>
  <ul>
    {#each PARTS as [name, x, y] (name)}
      <li style:left={`${x / 5}%`} style:top={`${(y / 472) * 100}%`}>{name}</li>
    {/each}
  </ul>
</div>
