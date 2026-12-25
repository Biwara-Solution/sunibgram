<script lang="ts">
  import type { AlgorithmText } from '#lib/features/about/texts/page.ts';
  import { strengthAfter } from './weights.ts';

  /** How strong a post still is. The slider moves the dot along the curve, with a mouse, a finger or the arrow keys. */
  let { t }: { t: AlgorithmText['age'] } = $props();
  let hours = $state(12);

  const DAYS = 48;
  const WIDTH = 640;
  const HEIGHT = 260;
  const x = (at: number) => (at / DAYS) * WIDTH;
  const y = (at: number) => HEIGHT - strengthAfter(at) * HEIGHT;
  const line = `M${Array.from({ length: DAYS + 1 }, (_, at) => `${x(at)} ${y(at).toFixed(1)}`).join('L')}`;
  const said = $derived(
    t.now.replace('{hours}', String(hours)).replace('{part}', String(Math.round(strengthAfter(hours) * 100))),
  );
</script>

<div class="about-age">
  <output for="about-age-hours">{said}</output>
  <div class="about-age-plot">
    <svg viewBox={`0 0 ${WIDTH} ${HEIGHT}`} preserveAspectRatio="none" aria-hidden="true">
      <path class="is-half" d={`M0 ${HEIGHT / 2}H${WIDTH}`} />
      <path class="is-under" d={`${line}V${HEIGHT}H0Z`} />
      <path class="is-line" d={line} />
    </svg>
    <span class="about-age-dot" style:left={`${(hours / DAYS) * 100}%`} style:top={`${(1 - strengthAfter(hours)) * 100}%`}
    ></span>
    <i style:top="0">100%</i>
    <i style:top="50%">50%</i>
  </div>
  <label for="about-age-hours">{t.label}</label>
  <input id="about-age-hours" type="range" min="0" max={DAYS} bind:value={hours} aria-valuetext={said} />
</div>
