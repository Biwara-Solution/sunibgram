<script lang="ts">
  import type { AlgorithmText } from '#lib/features/about/texts/page.ts';

  /** Six posts in the order of the feed. The names are the sample people of the demos. */
  let { t }: { t: AlgorithmText['turns'] } = $props();
  const posts = $derived([
    { name: 'nadia.f', note: t.first },
    { name: 'raka.adi' },
    { name: 'tania.l' },
    { name: 'dimas.p' },
    { name: 'yoga.s', note: t.fresh },
    { name: 'nadia.f', note: t.again },
  ]);
</script>

<ol class="about-turns">
  {#each posts as { name, note }, i (i)}
    <li class={note ? 'is-told' : undefined}>
      <span>{i + 1}</span>
      <b>{name}</b>
      {#if note}<p>{note}</p>{/if}
    </li>
  {/each}
</ol>
