<script lang="ts">
  import type { AlgorithmText } from '#lib/features/about/texts/page.ts';
  import { WEIGHTS } from './weights.ts';

  /** Bars from one line in the middle: to the right moves a post up, to the left moves it down. */
  let { t }: { t: AlgorithmText['weights'] } = $props();
  const lowest = Math.min(...Object.values(WEIGHTS));
  const highest = Math.max(...Object.values(WEIGHTS));
  const share = (points: number) => `${(Math.abs(points) / (highest - lowest)) * 100}%`;
  const signed = (points: number) => (points > 0 ? `+${points}` : `−${-points}`);
</script>

<div class="about-weights" style:--zero={share(lowest)}>
  <p class="about-weights-sides" aria-hidden="true"><span>{t.down}</span><span>{t.up}</span></p>
  <dl>
    {#each t.rows as { key, name, text } (key)}
      <div class={WEIGHTS[key] < 0 ? 'is-down' : undefined}>
        <dt>{name}</dt>
        <dd>
          <p>{text}</p>
          <div class="about-weight">
            <span style:width={share(WEIGHTS[key])}></span><b>{signed(WEIGHTS[key])}</b>
          </div>
        </dd>
      </div>
    {/each}
  </dl>
</div>
